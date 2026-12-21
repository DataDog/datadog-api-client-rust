// Attach security findings to a Linear issue returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;
use datadog_api_client::datadogV2::model::AttachLinearIssueRequest;
use datadog_api_client::datadogV2::model::AttachLinearIssueRequestData;
use datadog_api_client::datadogV2::model::AttachLinearIssueRequestDataAttributes;
use datadog_api_client::datadogV2::model::AttachLinearIssueRequestDataRelationships;
use datadog_api_client::datadogV2::model::CaseManagementIntegrationTemplate;
use datadog_api_client::datadogV2::model::CaseManagementIntegrationTemplateData;
use datadog_api_client::datadogV2::model::CaseManagementIntegrationTemplateDataType;
use datadog_api_client::datadogV2::model::CaseManagementProject;
use datadog_api_client::datadogV2::model::CaseManagementProjectData;
use datadog_api_client::datadogV2::model::CaseManagementProjectDataType;
use datadog_api_client::datadogV2::model::FindingData;
use datadog_api_client::datadogV2::model::FindingDataType;
use datadog_api_client::datadogV2::model::Findings;
use datadog_api_client::datadogV2::model::LinearIssuesDataType;

#[tokio::main]
async fn main() {
    let body = AttachLinearIssueRequest::new(AttachLinearIssueRequestData::new(
        AttachLinearIssueRequestDataAttributes::new(
            "https://linear.app/your-workspace/issue/ENG-123".to_string(),
        ),
        AttachLinearIssueRequestDataRelationships::new(Findings::new().data(vec![
            FindingData::new(
                "ZGVmLTAwcC1pZXJ-aS0wZjhjNjMyZDNmMzRlZTgzNw==".to_string(),
                FindingDataType::FINDINGS,
            ),
        ]))
        .integration_template(CaseManagementIntegrationTemplate::new(
            CaseManagementIntegrationTemplateData::new(
                "3f2a1b0c-8d7e-4f6a-9b5c-2d1e0f9a8b7c".to_string(),
                CaseManagementIntegrationTemplateDataType::INTEGRATION_TEMPLATES,
            ),
        ))
        .project(CaseManagementProject::new(CaseManagementProjectData::new(
            "aeadc05e-98a8-11ec-ac2c-da7ad0900001".to_string(),
            CaseManagementProjectDataType::PROJECTS,
        ))),
        LinearIssuesDataType::LINEAR_ISSUES,
    ));
    let configuration = datadog::Configuration::new();
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api.attach_linear_issue(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
