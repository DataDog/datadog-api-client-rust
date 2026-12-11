// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Definition of an event processor. The `type` property identifies the processor.
/// The two lookup processor variants share the `lookup-processor` type and differ by
/// their required `lookup_table` or `lookup_enrichment_table` property.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum EventPipelineProcessor {
    EventPipelineAggregationKeyProcessor(
        Box<crate::datadogV2::model::EventPipelineAggregationKeyProcessor>,
    ),
    EventPipelineArithmeticProcessor(
        Box<crate::datadogV2::model::EventPipelineArithmeticProcessor>,
    ),
    EventPipelineAttributeRemapper(Box<crate::datadogV2::model::EventPipelineAttributeRemapper>),
    EventPipelineCategoryProcessor(Box<crate::datadogV2::model::EventPipelineCategoryProcessor>),
    EventPipelineDateRemapper(Box<crate::datadogV2::model::EventPipelineDateRemapper>),
    EventPipelineGrokParser(Box<crate::datadogV2::model::EventPipelineGrokParser>),
    EventPipelineLookupProcessor(Box<crate::datadogV2::model::EventPipelineLookupProcessor>),
    EventPipelineReferenceTableLookupProcessor(
        Box<crate::datadogV2::model::EventPipelineReferenceTableLookupProcessor>,
    ),
    EventPipelineServiceRemapper(Box<crate::datadogV2::model::EventPipelineServiceRemapper>),
    EventPipelineStatusRemapper(Box<crate::datadogV2::model::EventPipelineStatusRemapper>),
    EventPipelineStringBuilderProcessor(
        Box<crate::datadogV2::model::EventPipelineStringBuilderProcessor>,
    ),
    EventPipelineVrlProcessor(Box<crate::datadogV2::model::EventPipelineVrlProcessor>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for EventPipelineProcessor {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::EventPipelineAggregationKeyProcessor>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(EventPipelineProcessor::EventPipelineAggregationKeyProcessor(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::EventPipelineArithmeticProcessor>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(EventPipelineProcessor::EventPipelineArithmeticProcessor(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::EventPipelineAttributeRemapper>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(EventPipelineProcessor::EventPipelineAttributeRemapper(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::EventPipelineCategoryProcessor>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(EventPipelineProcessor::EventPipelineCategoryProcessor(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::EventPipelineDateRemapper>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(EventPipelineProcessor::EventPipelineDateRemapper(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::EventPipelineGrokParser>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(EventPipelineProcessor::EventPipelineGrokParser(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::EventPipelineLookupProcessor>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(EventPipelineProcessor::EventPipelineLookupProcessor(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::EventPipelineReferenceTableLookupProcessor>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(EventPipelineProcessor::EventPipelineReferenceTableLookupProcessor(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::EventPipelineServiceRemapper>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(EventPipelineProcessor::EventPipelineServiceRemapper(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::EventPipelineStatusRemapper>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(EventPipelineProcessor::EventPipelineStatusRemapper(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::EventPipelineStringBuilderProcessor>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(EventPipelineProcessor::EventPipelineStringBuilderProcessor(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::EventPipelineVrlProcessor>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(EventPipelineProcessor::EventPipelineVrlProcessor(_v));
            }
        }

        return Ok(EventPipelineProcessor::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
