// Validate an observability pipeline with database source mssql engine returns
// "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_observability_pipelines::ObservabilityPipelinesAPI;
use datadog_api_client::datadogV2::model::ObservabilityPipelineAzureDataExplorerDestinationAuthManagedIdentity;
use datadog_api_client::datadogV2::model::ObservabilityPipelineAzureDataExplorerDestinationAuthManagedIdentityKind;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfig;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigDestinationItem;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigProcessorGroup;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigProcessorItem;
use datadog_api_client::datadogV2::model::ObservabilityPipelineConfigSourceItem;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDataAttributes;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatabaseSource;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatabaseSourceEngine;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineAuth;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineAuthCredential;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineAuthStrategy;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineType;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatabaseSourceQuery;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatabaseSourceQueryExecution;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatabaseSourceQueryExecutionMode;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatabaseSourceType;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogLogsDestination;
use datadog_api_client::datadogV2::model::ObservabilityPipelineDatadogLogsDestinationType;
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
                            ObservabilityPipelineConfigSourceItem::ObservabilityPipelineDatabaseSource(
                                Box::new(
                                    ObservabilityPipelineDatabaseSource::new(
                                        ObservabilityPipelineDatabaseSourceEngine::new(
                                            ObservabilityPipelineDatabaseSourceEngineType::MSSQL,
                                        )
                                            .auth(
                                                ObservabilityPipelineDatabaseSourceEngineAuth::new(
                                                    ObservabilityPipelineDatabaseSourceEngineAuthStrategy::ENTRA_ID,
                                                ).credential(
                                                    ObservabilityPipelineDatabaseSourceEngineAuthCredential
                                                    ::ObservabilityPipelineAzureDataExplorerDestinationAuthManagedIdentity(
                                                        Box::new(
                                                            ObservabilityPipelineAzureDataExplorerDestinationAuthManagedIdentity
                                                            ::new(
                                                                ObservabilityPipelineAzureDataExplorerDestinationAuthManagedIdentityKind
                                                                ::MANAGED_IDENTITY,
                                                            ),
                                                        ),
                                                    ),
                                                ),
                                            )
                                            .connection_string_key("SOURCE_DATABASE_CONNECTION_STRING".to_string()),
                                        "database-source".to_string(),
                                        vec![
                                            ObservabilityPipelineDatabaseSourceQuery::new(
                                                ObservabilityPipelineDatabaseSourceQueryExecution::new(
                                                    ObservabilityPipelineDatabaseSourceQueryExecutionMode::BATCH,
                                                ),
                                                "queries/recent_orders.sql".to_string(),
                                                "recent-orders".to_string(),
                                                "0 2 * * *".to_string(),
                                            )
                                        ],
                                        ObservabilityPipelineDatabaseSourceType::DATABASE,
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
                                vec!["database-source".to_string()],
                            ).processors(
                                vec![
                                    ObservabilityPipelineConfigProcessorItem::ObservabilityPipelineFilterProcessor(
                                        Box::new(
                                            ObservabilityPipelineFilterProcessor::new(
                                                true,
                                                "filter-processor".to_string(),
                                                "service:my-service".to_string(),
                                                ObservabilityPipelineFilterProcessorType::FILTER,
                                            ),
                                        ),
                                    )
                                ],
                            )
                        ],
                    ),
                    "Pipeline with Database Source MSSQL".to_string(),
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
