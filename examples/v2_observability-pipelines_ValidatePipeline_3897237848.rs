// Validate an observability pipeline with Archive Search destinations returns
// "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_observability_pipelines::ObservabilityPipelinesAPI;
use datadog_api_client::datadogV2::model::AzureStorageDestination;
use datadog_api_client::datadogV2::model::AzureStorageDestinationArchiveSearch;
use datadog_api_client::datadogV2::model::AzureStorageDestinationType;
use datadog_api_client::datadogV2::model::ObservabilityPipelineAmazonS3Destination;
use datadog_api_client::datadogV2::model::ObservabilityPipelineAmazonS3DestinationArchiveSearch;
use datadog_api_client::datadogV2::model::ObservabilityPipelineAmazonS3DestinationStorageClass;
use datadog_api_client::datadogV2::model::ObservabilityPipelineAmazonS3DestinationType;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfig;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigDestinationItem;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigPipelineType;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigSourceItem;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDataAttributes;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogAgentSource;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogAgentSourceType;
use datadog_api_client::datadogV2::model::ObservabilityPipelineGoogleCloudStorageDestination;
use datadog_api_client::datadogV2::model::ObservabilityPipelineGoogleCloudStorageDestinationArchiveSearch;
use datadog_api_client::datadogV2::model::ObservabilityPipelineGoogleCloudStorageDestinationStorageClass;
use datadog_api_client::datadogV2::model::ObservabilityPipelineGoogleCloudStorageDestinationType;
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
                            ObservabilityPipelineConfigDestinationItem::ObservabilityPipelineAmazonS3Destination(
                                Box::new(
                                    ObservabilityPipelineAmazonS3Destination::new(
                                        "test-archive".to_string(),
                                        "amazon_s3-archive".to_string(),
                                        vec!["logs-source".to_string()],
                                        "us-east-1".to_string(),
                                        ObservabilityPipelineAmazonS3DestinationStorageClass::STANDARD,
                                        ObservabilityPipelineAmazonS3DestinationType::AMAZON_S3,
                                    )
                                        .archive_search(
                                            Some(
                                                ObservabilityPipelineAmazonS3DestinationArchiveSearch::new()
                                                    .account_id(Some("123456789012".to_string()))
                                                    .enabled(Some(false))
                                                    .reconciled_archive_record_id(Some("test-archive-s3".to_string()))
                                                    .role_name(Some("".to_string())),
                                            ),
                                        )
                                        .key_prefix("logs/".to_string()),
                                ),
                            ),
                            ObservabilityPipelineConfigDestinationItem
                            ::ObservabilityPipelineGoogleCloudStorageDestination(
                                Box::new(
                                    ObservabilityPipelineGoogleCloudStorageDestination::new(
                                        "test-archive".to_string(),
                                        "google_cloud_storage-archive".to_string(),
                                        vec!["logs-source".to_string()],
                                        ObservabilityPipelineGoogleCloudStorageDestinationStorageClass::STANDARD,
                                        ObservabilityPipelineGoogleCloudStorageDestinationType::GOOGLE_CLOUD_STORAGE,
                                    ).archive_search(
                                        Some(
                                            ObservabilityPipelineGoogleCloudStorageDestinationArchiveSearch::new()
                                                .client_email(Some("test-archive@example.com".to_string()))
                                                .project_id(None),
                                        ),
                                    ),
                                ),
                            ),
                            ObservabilityPipelineConfigDestinationItem::AzureStorageDestination(
                                Box::new(
                                    AzureStorageDestination::new(
                                        "test-archive".to_string(),
                                        "azure_storage-archive".to_string(),
                                        vec!["logs-source".to_string()],
                                        AzureStorageDestinationType::AZURE_STORAGE,
                                    ).archive_search(
                                        Some(
                                            AzureStorageDestinationArchiveSearch::new()
                                                .client_id(Some("test-client".to_string()))
                                                .enabled(Some(true))
                                                .storage_account(Some("teststorage".to_string()))
                                                .tenant_id(Some("test-tenant".to_string())),
                                        ),
                                    ),
                                ),
                            )
                        ],
                        vec![
                            ObservabilityPipelineConfigSourceItem::ObservabilityPipelineDatadogAgentSource(
                                Box::new(
                                    ObservabilityPipelineDatadogAgentSource::new(
                                        "logs-source".to_string(),
                                        ObservabilityPipelineDatadogAgentSourceType::DATADOG_AGENT,
                                    ),
                                ),
                            )
                        ],
                    ).pipeline_type(ObservabilityPipelineConfigPipelineType::LOGS),
                    "Pipeline with Archive Search destinations".to_string(),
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
