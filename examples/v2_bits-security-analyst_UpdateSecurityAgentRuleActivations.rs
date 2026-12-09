// Bulk update detection rule activations returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentRuleActivationBulkItem;
use datadog_api_client::datadogV2::model::SecurityAgentRuleActivationsBulkUpdateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentRuleActivationsBulkUpdateData;
use datadog_api_client::datadogV2::model::SecurityAgentRuleActivationsBulkUpdateRequest;
use datadog_api_client::datadogV2::model::SecurityAgentRuleActivationsBulkUpdateType;

#[tokio::main]
async fn main() {
    let body = SecurityAgentRuleActivationsBulkUpdateRequest::new(
        SecurityAgentRuleActivationsBulkUpdateData::new(
            SecurityAgentRuleActivationsBulkUpdateAttributes::new(vec![
                SecurityAgentRuleActivationBulkItem::new(true, "abc-def-ghi".to_string()),
            ]),
            SecurityAgentRuleActivationsBulkUpdateType::RULE_ACTIVATIONS_BULK_UPDATE,
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_security_agent_rule_activations", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api.update_security_agent_rule_activations(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
