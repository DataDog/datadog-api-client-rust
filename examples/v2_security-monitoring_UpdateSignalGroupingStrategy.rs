// Update a user-defined signal grouping strategy returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;
use datadog_api_client::datadogV2::model::SignalGroupingRelatedSignals;
use datadog_api_client::datadogV2::model::SignalGroupingSignalSelection;
use datadog_api_client::datadogV2::model::SignalGroupingStrategiesType;
use datadog_api_client::datadogV2::model::SignalGroupingStrategySpec;
use datadog_api_client::datadogV2::model::SignalGroupingStrategySpecKeyPart;
use datadog_api_client::datadogV2::model::SignalGroupingStrategyUpdateAttributes;
use datadog_api_client::datadogV2::model::SignalGroupingStrategyUpdateData;
use datadog_api_client::datadogV2::model::SignalGroupingStrategyUpdateRequest;
use datadog_api_client::datadogV2::model::SignalGroupingUserDefinedStrategyType;

#[tokio::main]
async fn main() {
    // there is a valid "signal_grouping_strategy" in the system
    let signal_grouping_strategy_data_attributes_version: i64 =
        std::env::var("SIGNAL_GROUPING_STRATEGY_DATA_ATTRIBUTES_VERSION")
            .unwrap()
            .parse()
            .unwrap();
    let signal_grouping_strategy_data_id =
        std::env::var("SIGNAL_GROUPING_STRATEGY_DATA_ID").unwrap();
    let body = SignalGroupingStrategyUpdateRequest::new(SignalGroupingStrategyUpdateData::new(
        SignalGroupingStrategyUpdateAttributes::new(
            signal_grouping_strategy_data_attributes_version.clone(),
        )
        .description("Groups security signals about the same user.".to_string())
        .name("Example-Security-Monitoring".to_string())
        .spec(SignalGroupingStrategySpec::new(
            "user".to_string(),
            vec![SignalGroupingStrategySpecKeyPart::new(
                "user".to_string(),
                vec!["@usr.id".to_string()],
            )],
            SignalGroupingRelatedSignals::new("*".to_string()).lookback(86400),
            SignalGroupingSignalSelection::new("@workflow.rule.type:log_detection".to_string()),
        ))
        .strategy_type(SignalGroupingUserDefinedStrategyType::USER_DEFINED),
        signal_grouping_strategy_data_id.clone(),
        SignalGroupingStrategiesType::SIGNAL_GROUPING_STRATEGIES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_signal_grouping_strategy", true);
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api
        .update_signal_grouping_strategy(signal_grouping_strategy_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
