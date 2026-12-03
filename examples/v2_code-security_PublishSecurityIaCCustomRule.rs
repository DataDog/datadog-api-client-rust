// Publish or unpublish an IaC custom rule returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_code_security::CodeSecurityAPI;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRulePublishAttributes;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRulePublishData;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRulePublishRequest;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRuleType;

#[tokio::main]
async fn main() {
    let body = SecurityIaCCustomRulePublishRequest::new(SecurityIaCCustomRulePublishData::new(
        SecurityIaCCustomRulePublishAttributes::new(true),
        "custom-terraform-aws-s3-bucket-without-encryption".to_string(),
        SecurityIaCCustomRuleType::IAC_CUSTOM_RULES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.publish_security_ia_c_custom_rule", true);
    let api = CodeSecurityAPI::with_config(configuration);
    let resp = api
        .publish_security_ia_c_custom_rule("rule_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
