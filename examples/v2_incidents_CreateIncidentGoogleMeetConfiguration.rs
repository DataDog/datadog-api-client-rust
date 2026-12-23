// Create an incident Google Meet configuration returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentGoogleMeetConfigurationDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentGoogleMeetConfigurationDataRequest;
use datadog_api_client::datadogV2::model::IncidentGoogleMeetConfigurationRelationshipsRequest;
use datadog_api_client::datadogV2::model::IncidentGoogleMeetConfigurationRequest;
use datadog_api_client::datadogV2::model::IncidentGoogleMeetConfigurationType;
use datadog_api_client::datadogV2::model::IncidentTypeType;
use datadog_api_client::datadogV2::model::RelationshipToIncidentType;
use datadog_api_client::datadogV2::model::RelationshipToIncidentTypeData;

#[tokio::main]
async fn main() {
    let body = IncidentGoogleMeetConfigurationRequest::new(
        IncidentGoogleMeetConfigurationDataRequest::new(
            IncidentGoogleMeetConfigurationDataAttributesRequest::new(true, false),
            IncidentGoogleMeetConfigurationRelationshipsRequest::new(
                RelationshipToIncidentType::new(RelationshipToIncidentTypeData::new(
                    "00000000-0000-0000-0000-000000000000".to_string(),
                    IncidentTypeType::INCIDENT_TYPES,
                )),
            ),
            IncidentGoogleMeetConfigurationType::GOOGLE_MEET_CONFIGURATIONS,
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.create_incident_google_meet_configuration", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api.create_incident_google_meet_configuration(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
