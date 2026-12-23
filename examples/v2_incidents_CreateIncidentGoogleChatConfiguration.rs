// Create an incident Google Chat configuration returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentGoogleChatConfigurationDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentGoogleChatConfigurationDataRequest;
use datadog_api_client::datadogV2::model::IncidentGoogleChatConfigurationRelationshipsRequest;
use datadog_api_client::datadogV2::model::IncidentGoogleChatConfigurationRequest;
use datadog_api_client::datadogV2::model::IncidentGoogleChatConfigurationType;
use datadog_api_client::datadogV2::model::IncidentTypeType;
use datadog_api_client::datadogV2::model::RelationshipToIncidentType;
use datadog_api_client::datadogV2::model::RelationshipToIncidentTypeData;

#[tokio::main]
async fn main() {
    let body = IncidentGoogleChatConfigurationRequest::new(
        IncidentGoogleChatConfigurationDataRequest::new(
            IncidentGoogleChatConfigurationDataAttributesRequest::new(
                "my-domain".to_string(),
                "{{incident.title}}".to_string(),
                "123456789".to_string(),
                "America/New_York".to_string(),
            ),
            IncidentGoogleChatConfigurationRelationshipsRequest::new(
                RelationshipToIncidentType::new(RelationshipToIncidentTypeData::new(
                    "00000000-0000-0000-0000-000000000000".to_string(),
                    IncidentTypeType::INCIDENT_TYPES,
                )),
            ),
            IncidentGoogleChatConfigurationType::GOOGLE_CHAT_CONFIGURATIONS,
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.create_incident_google_chat_configuration", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api.create_incident_google_chat_configuration(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
