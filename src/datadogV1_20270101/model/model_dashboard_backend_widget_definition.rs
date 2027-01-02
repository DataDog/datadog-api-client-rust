// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Definition of a dashboard widget.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum DashboardBackendWidgetDefinition {
    AlertGraphWidgetDefinition(Box<crate::datadogV1_20270101::model::AlertGraphWidgetDefinition>),
    AlertValueWidgetDefinition(Box<crate::datadogV1_20270101::model::AlertValueWidgetDefinition>),
    BarChartWidgetDefinition(Box<crate::datadogV1_20270101::model::BarChartWidgetDefinition>),
    ChangeWidgetDefinition(Box<crate::datadogV1_20270101::model::ChangeWidgetDefinition>),
    CheckStatusWidgetDefinition(Box<crate::datadogV1_20270101::model::CheckStatusWidgetDefinition>),
    CohortWidgetDefinition(Box<crate::datadogV1_20270101::model::CohortWidgetDefinition>),
    DistributionWidgetDefinition(
        Box<crate::datadogV1_20270101::model::DistributionWidgetDefinition>,
    ),
    EmbeddedAppWidgetDefinition(Box<crate::datadogV1_20270101::model::EmbeddedAppWidgetDefinition>),
    EventStreamWidgetDefinition(Box<crate::datadogV1_20270101::model::EventStreamWidgetDefinition>),
    EventTimelineWidgetDefinition(
        Box<crate::datadogV1_20270101::model::EventTimelineWidgetDefinition>,
    ),
    FreeTextWidgetDefinition(Box<crate::datadogV1_20270101::model::FreeTextWidgetDefinition>),
    FunnelWidgetDefinition(Box<crate::datadogV1_20270101::model::FunnelWidgetDefinition>),
    GeomapWidgetDefinition(Box<crate::datadogV1_20270101::model::GeomapWidgetDefinition>),
    GroupWidgetDefinition(Box<crate::datadogV1_20270101::model::GroupWidgetDefinition>),
    HeatgridWidgetDefinition(Box<crate::datadogV1_20270101::model::HeatgridWidgetDefinition>),
    HeatMapWidgetDefinition(Box<crate::datadogV1_20270101::model::HeatMapWidgetDefinition>),
    HostMapWidgetDefinition(Box<crate::datadogV1_20270101::model::HostMapWidgetDefinition>),
    IFrameWidgetDefinition(Box<crate::datadogV1_20270101::model::IFrameWidgetDefinition>),
    ImageWidgetDefinition(Box<crate::datadogV1_20270101::model::ImageWidgetDefinition>),
    JourneyMapWidgetDefinition(Box<crate::datadogV1_20270101::model::JourneyMapWidgetDefinition>),
    ListStreamWidgetDefinition(Box<crate::datadogV1_20270101::model::ListStreamWidgetDefinition>),
    LogStreamWidgetDefinition(Box<crate::datadogV1_20270101::model::LogStreamWidgetDefinition>),
    MonitorSummaryWidgetDefinition(
        Box<crate::datadogV1_20270101::model::MonitorSummaryWidgetDefinition>,
    ),
    NoteWidgetDefinition(Box<crate::datadogV1_20270101::model::NoteWidgetDefinition>),
    PointPlotWidgetDefinition(Box<crate::datadogV1_20270101::model::PointPlotWidgetDefinition>),
    PowerpackWidgetDefinition(Box<crate::datadogV1_20270101::model::PowerpackWidgetDefinition>),
    TableWidgetDefinition(Box<crate::datadogV1_20270101::model::TableWidgetDefinition>),
    QueryValueWidgetDefinition(Box<crate::datadogV1_20270101::model::QueryValueWidgetDefinition>),
    RetentionCurveWidgetDefinition(
        Box<crate::datadogV1_20270101::model::RetentionCurveWidgetDefinition>,
    ),
    RunWorkflowWidgetDefinition(Box<crate::datadogV1_20270101::model::RunWorkflowWidgetDefinition>),
    SankeyWidgetDefinition(Box<crate::datadogV1_20270101::model::SankeyWidgetDefinition>),
    ScatterPlotWidgetDefinition(Box<crate::datadogV1_20270101::model::ScatterPlotWidgetDefinition>),
    ServiceMapWidgetDefinition(Box<crate::datadogV1_20270101::model::ServiceMapWidgetDefinition>),
    SLOWidgetDefinition(Box<crate::datadogV1_20270101::model::SLOWidgetDefinition>),
    SLOListWidgetDefinition(Box<crate::datadogV1_20270101::model::SLOListWidgetDefinition>),
    SplitGraphWidgetDefinition(Box<crate::datadogV1_20270101::model::SplitGraphWidgetDefinition>),
    SunburstWidgetDefinition(Box<crate::datadogV1_20270101::model::SunburstWidgetDefinition>),
    TimeseriesWidgetDefinition(Box<crate::datadogV1_20270101::model::TimeseriesWidgetDefinition>),
    ToplistWidgetDefinition(Box<crate::datadogV1_20270101::model::ToplistWidgetDefinition>),
    TopologyMapWidgetDefinition(Box<crate::datadogV1_20270101::model::TopologyMapWidgetDefinition>),
    ServiceSummaryWidgetDefinition(
        Box<crate::datadogV1_20270101::model::ServiceSummaryWidgetDefinition>,
    ),
    TreeMapWidgetDefinition(Box<crate::datadogV1_20270101::model::TreeMapWidgetDefinition>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for DashboardBackendWidgetDefinition {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::AlertGraphWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::AlertGraphWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::AlertValueWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::AlertValueWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::BarChartWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::BarChartWidgetDefinition(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ChangeWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::ChangeWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::CheckStatusWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::CheckStatusWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::CohortWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::CohortWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::DistributionWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::EmbeddedAppWidgetDefinition>,
        >(value.clone())
        {
            match *_v {
                crate::datadogV1_20270101::model::EmbeddedAppWidgetDefinition::UnparsedObject(
                    _v,
                ) => {}
                _ => return Ok(DashboardBackendWidgetDefinition::EmbeddedAppWidgetDefinition(_v)),
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::EventStreamWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::EventStreamWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::EventTimelineWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::EventTimelineWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::FreeTextWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::FreeTextWidgetDefinition(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::FunnelWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::FunnelWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::GeomapWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GroupWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::GroupWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::HeatgridWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::HeatgridWidgetDefinition(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::HeatMapWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::HeatMapWidgetDefinition(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::HostMapWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::HostMapWidgetDefinition(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::IFrameWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::IFrameWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ImageWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::ImageWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::JourneyMapWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::JourneyMapWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ListStreamWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::ListStreamWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::LogStreamWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::LogStreamWidgetDefinition(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::MonitorSummaryWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::MonitorSummaryWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::NoteWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::NoteWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::PointPlotWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::PointPlotWidgetDefinition(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::PowerpackWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::PowerpackWidgetDefinition(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TableWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::TableWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryValueWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::QueryValueWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::RetentionCurveWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::RetentionCurveWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::RunWorkflowWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::RunWorkflowWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::SankeyWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::SankeyWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ScatterPlotWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::ScatterPlotWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ServiceMapWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::ServiceMapWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::SLOWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::SLOWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::SLOListWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::SLOListWidgetDefinition(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::SplitGraphWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::SplitGraphWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::SunburstWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::SunburstWidgetDefinition(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TimeseriesWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::TimeseriesWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ToplistWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::ToplistWidgetDefinition(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TopologyMapWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::TopologyMapWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ServiceSummaryWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::ServiceSummaryWidgetDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TreeMapWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DashboardBackendWidgetDefinition::TreeMapWidgetDefinition(
                    _v,
                ));
            }
        }

        return Ok(DashboardBackendWidgetDefinition::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
