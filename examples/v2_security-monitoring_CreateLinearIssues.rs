// Create Linear issues for security findings returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;
use datadog_api_client::datadogV2::model::CaseManagementIntegrationTemplate;
use datadog_api_client::datadogV2::model::CaseManagementIntegrationTemplateData;
use datadog_api_client::datadogV2::model::CaseManagementIntegrationTemplateDataType;
use datadog_api_client::datadogV2::model::CaseManagementProject;
use datadog_api_client::datadogV2::model::CaseManagementProjectData;
use datadog_api_client::datadogV2::model::CaseManagementProjectDataType;
use datadog_api_client::datadogV2::model::CasePriority;
use datadog_api_client::datadogV2::model::CreateLinearIssueRequestArray;
use datadog_api_client::datadogV2::model::CreateLinearIssueRequestData;
use datadog_api_client::datadogV2::model::CreateLinearIssueRequestDataAttributes;
use datadog_api_client::datadogV2::model::CreateLinearIssueRequestDataRelationships;
use datadog_api_client::datadogV2::model::FindingData;
use datadog_api_client::datadogV2::model::FindingDataType;
use datadog_api_client::datadogV2::model::Findings;
use datadog_api_client::datadogV2::model::LinearIssuesDataType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = CreateLinearIssueRequestArray::new(vec![CreateLinearIssueRequestData::new(
        LinearIssuesDataType::LINEAR_ISSUES,
    )
    .attributes(
        CreateLinearIssueRequestDataAttributes::new()
            .assignee_id("f315bdaf-9ee7-4808-a9c1-99c15bf0f4d0".to_string())
            .description("A description of the Linear issue.".to_string())
            .due_date("2026-01-31".to_string())
            .label_ids(vec!["a1b2c3d4-5e6f-7a8b-9c0d-1e2f3a4b5c6d".to_string()])
            .linear_project_id("d4c3b2a1-6f5e-8b7a-0d9c-2f1e4a3b6c5d".to_string())
            .priority(CasePriority::NOT_DEFINED)
            .title("A title for the Linear issue.".to_string())
            .type_id(
                Uuid::parse_str("00000000-0000-0000-0000-000000000003").expect("invalid UUID"),
            ),
    )
    .relationships(
        CreateLinearIssueRequestDataRelationships::new(Findings::new().data(vec![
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
    )]);
    let configuration = datadog::Configuration::new();
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api.create_linear_issues(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
