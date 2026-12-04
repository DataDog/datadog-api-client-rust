// List the revisions of an IaC custom rule returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_code_security::CodeSecurityAPI;
use datadog_api_client::datadogV2::api_code_security::ListSecurityIaCCustomRuleRevisionsOptionalParams;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.list_security_ia_c_custom_rule_revisions", true);
    let api = CodeSecurityAPI::with_config(configuration);
    let resp = api
        .list_security_ia_c_custom_rule_revisions(
            "rule_id".to_string(),
            ListSecurityIaCCustomRuleRevisionsOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
