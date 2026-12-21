// Create ServiceNow tickets for security findings returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;
use datadog_api_client::datadogV2::model::CaseManagementIntegrationTemplate;
use datadog_api_client::datadogV2::model::CaseManagementIntegrationTemplateData;
use datadog_api_client::datadogV2::model::CaseManagementIntegrationTemplateDataType;
use datadog_api_client::datadogV2::model::CaseManagementProject;
use datadog_api_client::datadogV2::model::CaseManagementProjectData;
use datadog_api_client::datadogV2::model::CaseManagementProjectDataType;
use datadog_api_client::datadogV2::model::CasePriority;
use datadog_api_client::datadogV2::model::CreateServiceNowTicketRequestArray;
use datadog_api_client::datadogV2::model::CreateServiceNowTicketRequestData;
use datadog_api_client::datadogV2::model::CreateServiceNowTicketRequestDataAttributes;
use datadog_api_client::datadogV2::model::CreateServiceNowTicketRequestDataRelationships;
use datadog_api_client::datadogV2::model::FindingData;
use datadog_api_client::datadogV2::model::FindingDataType;
use datadog_api_client::datadogV2::model::Findings;
use datadog_api_client::datadogV2::model::ServiceNowTicketsDataType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body =
        CreateServiceNowTicketRequestArray::new(vec![CreateServiceNowTicketRequestData::new(
            CreateServiceNowTicketRequestDataRelationships::new(Findings::new().data(vec![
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
            ServiceNowTicketsDataType::SERVICENOW_TICKETS,
        )
        .attributes(
            CreateServiceNowTicketRequestDataAttributes::new()
                .assignee_id("f315bdaf-9ee7-4808-a9c1-99c15bf0f4d0".to_string())
                .description("A description of the ServiceNow ticket.".to_string())
                .due_date("2026-01-31".to_string())
                .priority(CasePriority::NOT_DEFINED)
                .title("A title for the ServiceNow ticket.".to_string())
                .type_id(
                    Uuid::parse_str("00000000-0000-0000-0000-000000000003").expect("invalid UUID"),
                ),
        )]);
    let configuration = datadog::Configuration::new();
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api.create_service_now_tickets(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
