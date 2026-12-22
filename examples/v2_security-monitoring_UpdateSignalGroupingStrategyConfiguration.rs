// Update a signal grouping strategy configuration returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;
use datadog_api_client::datadogV2::model::SignalGroupingStrategiesConfigurationType;
use datadog_api_client::datadogV2::model::SignalGroupingStrategyConfigurationUpdateAttributes;
use datadog_api_client::datadogV2::model::SignalGroupingStrategyConfigurationUpdateData;
use datadog_api_client::datadogV2::model::SignalGroupingStrategyConfigurationUpdateRequest;
use serde_json::Value;
use std::collections::BTreeMap;

#[tokio::main]
async fn main() {
    let body = SignalGroupingStrategyConfigurationUpdateRequest::new(
        SignalGroupingStrategyConfigurationUpdateData::new(
            SignalGroupingStrategyConfigurationUpdateAttributes::new(BTreeMap::from([(
                "lookback".to_string(),
                Value::from(86400),
            )])),
            "repeated_detection".to_string(),
            SignalGroupingStrategiesConfigurationType::SIGNAL_GROUPING_STRATEGIES_CONFIGURATION,
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.update_signal_grouping_strategy_configuration", true);
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api
        .update_signal_grouping_strategy_configuration("repeated_detection".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
