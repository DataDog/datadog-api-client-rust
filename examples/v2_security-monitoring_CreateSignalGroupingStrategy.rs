// Create a user-defined signal grouping strategy returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;
use datadog_api_client::datadogV2::model::SignalGroupingRelatedSignals;
use datadog_api_client::datadogV2::model::SignalGroupingSignalSelection;
use datadog_api_client::datadogV2::model::SignalGroupingStrategiesType;
use datadog_api_client::datadogV2::model::SignalGroupingStrategyCreateAttributes;
use datadog_api_client::datadogV2::model::SignalGroupingStrategyCreateData;
use datadog_api_client::datadogV2::model::SignalGroupingStrategyCreateRequest;
use datadog_api_client::datadogV2::model::SignalGroupingStrategySpec;
use datadog_api_client::datadogV2::model::SignalGroupingStrategySpecKeyPart;
use datadog_api_client::datadogV2::model::SignalGroupingUserDefinedStrategyType;

#[tokio::main]
async fn main() {
    let body = SignalGroupingStrategyCreateRequest::new(SignalGroupingStrategyCreateData::new(
        SignalGroupingStrategyCreateAttributes::new(
            "Example-Security-Monitoring".to_string(),
            SignalGroupingStrategySpec::new(
                "user".to_string(),
                vec![SignalGroupingStrategySpecKeyPart::new(
                    "user".to_string(),
                    vec!["@usr.id".to_string()],
                )],
                SignalGroupingRelatedSignals::new("*".to_string()).lookback(86400),
                SignalGroupingSignalSelection::new("@workflow.rule.type:log_detection".to_string()),
            ),
        )
        .description("Groups security signals about the same user.".to_string())
        .strategy_type(SignalGroupingUserDefinedStrategyType::USER_DEFINED),
        SignalGroupingStrategiesType::SIGNAL_GROUPING_STRATEGIES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_signal_grouping_strategy", true);
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api.create_signal_grouping_strategy(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
