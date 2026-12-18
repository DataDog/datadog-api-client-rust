// Validate a metrics pipeline with Datadog Metrics destination routes returns
// "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_observability_pipelines::ObservabilityPipelinesAPI;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfig;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigDestinationItem;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigPipelineType;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigProcessorGroup;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigProcessorItem;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigSourceItem;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDataAttributes;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogAgentSource;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogAgentSourceType;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogMetricsDestination;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogMetricsDestinationRoute;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogMetricsDestinationType;
use datadog_api_client::datadogV2::model::ObservabilityPipelineFilterProcessor;
use datadog_api_client::datadogV2::model::ObservabilityPipelineFilterProcessorType;
use datadog_api_client::datadogV2::model::ObservabilityPipelineSpec;
use datadog_api_client::datadogV2::model::ObservabilityPipelineSpecData;

#[tokio::main]
async fn main() {
    let body =
        ObservabilityPipelineSpec::new(
            ObservabilityPipelineSpecData::new(
                ObservabilityPipelineDataAttributes::new(
                    ObservabilityPipelineConfig::new(
                        vec![
                            ObservabilityPipelineConfigDestinationItem::ObservabilityPipelineDatadogMetricsDestination(
                                Box::new(
                                    ObservabilityPipelineDatadogMetricsDestination::new(
                                        "datadog-metrics-destination".to_string(),
                                        vec!["my-processor-group".to_string()],
                                        ObservabilityPipelineDatadogMetricsDestinationType::DATADOG_METRICS,
                                    ).routes(
                                        vec![
                                            ObservabilityPipelineDatadogMetricsDestinationRoute::new(
                                                "API_KEY_IDENTIFIER".to_string(),
                                                "name:checkout.*".to_string(),
                                                "datadog-metrics-route-us1".to_string(),
                                                "us1".to_string(),
                                            ).name("Production metrics".to_string()),
                                            ObservabilityPipelineDatadogMetricsDestinationRoute::new(
                                                "EU_API_KEY_IDENTIFIER".to_string(),
                                                "name:payments.*".to_string(),
                                                "datadog-metrics-route-eu".to_string(),
                                                "eu".to_string(),
                                            )
                                        ],
                                    ),
                                ),
                            )
                        ],
                        vec![
                            ObservabilityPipelineConfigSourceItem::ObservabilityPipelineDatadogAgentSource(
                                Box::new(
                                    ObservabilityPipelineDatadogAgentSource::new(
                                        "datadog-agent-source".to_string(),
                                        ObservabilityPipelineDatadogAgentSourceType::DATADOG_AGENT,
                                    ),
                                ),
                            )
                        ],
                    )
                        .pipeline_type(ObservabilityPipelineConfigPipelineType::METRICS)
                        .processor_groups(
                            vec![
                                ObservabilityPipelineConfigProcessorGroup::new(
                                    true,
                                    "my-processor-group".to_string(),
                                    "*".to_string(),
                                    vec!["datadog-agent-source".to_string()],
                                ).processors(
                                    vec![
                                        ObservabilityPipelineConfigProcessorItem::ObservabilityPipelineFilterProcessor(
                                            Box::new(
                                                ObservabilityPipelineFilterProcessor::new(
                                                    true,
                                                    "filter-processor".to_string(),
                                                    "*".to_string(),
                                                    ObservabilityPipelineFilterProcessorType::FILTER,
                                                ),
                                            ),
                                        )
                                    ],
                                )
                            ],
                        ),
                    "Metrics Pipeline with Datadog Metrics Routes".to_string(),
                ),
                "pipelines".to_string(),
            ),
        );
    let configuration = datadog::Configuration::new();
    let api = ObservabilityPipelinesAPI::with_config(configuration);
    let resp = api.validate_pipeline(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
