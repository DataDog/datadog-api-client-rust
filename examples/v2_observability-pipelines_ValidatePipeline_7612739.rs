// Validate an observability pipeline with Splunk TCP source client_identity
// allowlist file returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_observability_pipelines::ObservabilityPipelinesAPI;
use datadog_api_client::datadogV2::model::ObservabilityPipelineClientIdentity;
use datadog_api_client::datadogV2::model::ObservabilityPipelineClientIdentityMode;
use datadog_api_client::datadogV2::model::ObservabilityPipelineClientIdentityWithAllowlistFile;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfig;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigDestinationItem;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigProcessorGroup;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigProcessorItem;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigSourceItem;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDataAttributes;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogLogsDestination;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogLogsDestinationType;
use datadog_api_client::datadogV2::model::ObservabilityPipelineFilterProcessor;
use datadog_api_client::datadogV2::model::ObservabilityPipelineFilterProcessorType;
use datadog_api_client::datadogV2::model::ObservabilityPipelineMtlsServerTlsWithClientIdentity;
use datadog_api_client::datadogV2::model::ObservabilityPipelineSpec;
use datadog_api_client::datadogV2::model::ObservabilityPipelineSpecData;
use datadog_api_client::datadogV2::model::ObservabilityPipelineSplunkTcpSource;
use datadog_api_client::datadogV2::model::ObservabilityPipelineSplunkTcpSourceType;

#[tokio::main]
async fn main() {
    let body =
        ObservabilityPipelineSpec::new(
            ObservabilityPipelineSpecData::new(
                ObservabilityPipelineDataAttributes::new(
                    ObservabilityPipelineConfig::new(
                        vec![
                            ObservabilityPipelineConfigDestinationItem::ObservabilityPipelineDatadogLogsDestination(
                                Box::new(
                                    ObservabilityPipelineDatadogLogsDestination::new(
                                        "datadog-logs-destination".to_string(),
                                        vec!["my-processor-group".to_string()],
                                        ObservabilityPipelineDatadogLogsDestinationType::DATADOG_LOGS,
                                    ),
                                ),
                            )
                        ],
                        vec![
                            ObservabilityPipelineConfigSourceItem::ObservabilityPipelineSplunkTcpSource(
                                Box::new(
                                    ObservabilityPipelineSplunkTcpSource::new(
                                        "splunk-tcp-source".to_string(),
                                        ObservabilityPipelineSplunkTcpSourceType::SPLUNK_TCP,
                                    ).tls(
                                        ObservabilityPipelineMtlsServerTlsWithClientIdentity::new(
                                            "/path/to/cert.crt".to_string(),
                                        )
                                            .ca_file("/path/to/ca.crt".to_string())
                                            .client_identity(
                                                ObservabilityPipelineClientIdentity
                                                ::ObservabilityPipelineClientIdentityWithAllowlistFile(
                                                    Box::new(
                                                        ObservabilityPipelineClientIdentityWithAllowlistFile::new(
                                                            "client-allowlist.yaml".to_string(),
                                                        ).mode(ObservabilityPipelineClientIdentityMode::AUDIT),
                                                    ),
                                                ),
                                            )
                                            .key_file("/path/to/key.key".to_string())
                                            .verify_certificate(true),
                                    ),
                                ),
                            )
                        ],
                    ).processor_groups(
                        vec![
                            ObservabilityPipelineConfigProcessorGroup::new(
                                true,
                                "my-processor-group".to_string(),
                                "service:my-service".to_string(),
                                vec!["splunk-tcp-source".to_string()],
                            ).processors(
                                vec![
                                    ObservabilityPipelineConfigProcessorItem::ObservabilityPipelineFilterProcessor(
                                        Box::new(
                                            ObservabilityPipelineFilterProcessor::new(
                                                true,
                                                "filter-processor".to_string(),
                                                "status:error".to_string(),
                                                ObservabilityPipelineFilterProcessorType::FILTER,
                                            ),
                                        ),
                                    )
                                ],
                            )
                        ],
                    ),
                    "Pipeline with Splunk TCP client identity".to_string(),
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
