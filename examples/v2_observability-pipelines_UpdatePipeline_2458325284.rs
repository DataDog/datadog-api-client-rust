// Update a pipeline preserves opaque UI metadata
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_observability_pipelines::ObservabilityPipelinesAPI;
use datadog_api_client::datadogV2::model::ObservabilityPipeline;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfig;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigDestinationItem;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigProcessorGroup;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigProcessorItem;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigSourceItem;
use datadog_api_client::datadogV2::model::ObservabilityPipelineData;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDataAttributes;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogAgentSource;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogAgentSourceType;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogLogsDestination;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogLogsDestinationType;
use datadog_api_client::datadogV2::model::ObservabilityPipelineFilterProcessor;
use datadog_api_client::datadogV2::model::ObservabilityPipelineFilterProcessorType;

#[tokio::main]
async fn main() {
    // there is a valid "pipeline_with_ui_metadata" in the system
    let pipeline_with_ui_metadata_data_attributes_config_ui_metadata =
        std::env::var("PIPELINE_WITH_UI_METADATA_DATA_ATTRIBUTES_CONFIG_UI_METADATA").unwrap();
    let pipeline_with_ui_metadata_data_id =
        std::env::var("PIPELINE_WITH_UI_METADATA_DATA_ID").unwrap();
    let body =
        ObservabilityPipeline::new(
            ObservabilityPipelineData::new(
                ObservabilityPipelineDataAttributes::new(
                    ObservabilityPipelineConfig::new(
                        vec![
                            ObservabilityPipelineConfigDestinationItem::ObservabilityPipelineDatadogLogsDestination(
                                Box::new(
                                    ObservabilityPipelineDatadogLogsDestination::new(
                                        "destination-1".to_string(),
                                        vec!["group-1".to_string()],
                                        ObservabilityPipelineDatadogLogsDestinationType::DATADOG_LOGS,
                                    ),
                                ),
                            )
                        ],
                        vec![
                            ObservabilityPipelineConfigSourceItem::ObservabilityPipelineDatadogAgentSource(
                                Box::new(
                                    ObservabilityPipelineDatadogAgentSource::new(
                                        "source-1".to_string(),
                                        ObservabilityPipelineDatadogAgentSourceType::DATADOG_AGENT,
                                    ),
                                ),
                            )
                        ],
                    )
                        .processor_groups(
                            vec![
                                ObservabilityPipelineConfigProcessorGroup::new(
                                    true,
                                    "group-1".to_string(),
                                    "*".to_string(),
                                    vec!["source-1".to_string()],
                                ).processors(
                                    vec![
                                        ObservabilityPipelineConfigProcessorItem::ObservabilityPipelineFilterProcessor(
                                            Box::new(
                                                ObservabilityPipelineFilterProcessor::new(
                                                    true,
                                                    "filter-1".to_string(),
                                                    "*".to_string(),
                                                    ObservabilityPipelineFilterProcessorType::FILTER,
                                                ),
                                            ),
                                        )
                                    ],
                                )
                            ],
                        )
                        .ui_metadata(pipeline_with_ui_metadata_data_attributes_config_ui_metadata.clone()),
                    "Updated UI metadata Example-Observability-Pipeline".to_string(),
                ),
                pipeline_with_ui_metadata_data_id.clone(),
                "pipelines".to_string(),
            ),
        );
    let configuration = datadog::Configuration::new();
    let api = ObservabilityPipelinesAPI::with_config(configuration);
    let resp = api
        .update_pipeline(pipeline_with_ui_metadata_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
