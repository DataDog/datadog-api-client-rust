// Create an incident transition form returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentTransitionFormDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentTransitionFormDataRequest;
use datadog_api_client::datadogV2::model::IncidentTransitionFormElement;
use datadog_api_client::datadogV2::model::IncidentTransitionFormElementType;
use datadog_api_client::datadogV2::model::IncidentTransitionFormIncidentTypeRelationship;
use datadog_api_client::datadogV2::model::IncidentTransitionFormIncidentTypeRelationshipData;
use datadog_api_client::datadogV2::model::IncidentTransitionFormRelationshipsRequest;
use datadog_api_client::datadogV2::model::IncidentTransitionFormRequest;
use datadog_api_client::datadogV2::model::IncidentTransitionFormType;
use datadog_api_client::datadogV2::model::IncidentTypeType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = IncidentTransitionFormRequest::new(IncidentTransitionFormDataRequest::new(
        IncidentTransitionFormDataAttributesRequest::new(
            vec![IncidentTransitionFormElement::new(
                IncidentTransitionFormElementType::USER_DEFINED_FIELD,
                "00000000-0000-0000-0000-000000000003".to_string(),
                true,
            )],
            "resolved".to_string(),
        ),
        IncidentTransitionFormRelationshipsRequest::new(
            IncidentTransitionFormIncidentTypeRelationship::new(
                IncidentTransitionFormIncidentTypeRelationshipData::new(
                    Uuid::parse_str("00000000-0000-0000-0000-000000000001").expect("invalid UUID"),
                    IncidentTypeType::INCIDENT_TYPES,
                ),
            ),
        ),
        IncidentTransitionFormType::TRANSITION_FORMS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_incident_transition_form", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api.create_incident_transition_form(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
