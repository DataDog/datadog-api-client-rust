// Move an item into a notebook folder returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_notebook_folders::NotebookFoldersAPI;
use datadog_api_client::datadogV2::model::FolderItemParentAddRequest;
use datadog_api_client::datadogV2::model::FolderResourceIdentifier;
use datadog_api_client::datadogV2::model::FolderType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = FolderItemParentAddRequest::new(FolderResourceIdentifier::new(
        Uuid::parse_str("44444444-4444-4444-8444-444444444444").expect("invalid UUID"),
        FolderType::FOLDERS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.add_folder_item_parent", true);
    let api = NotebookFoldersAPI::with_config(configuration);
    let resp = api
        .add_folder_item_parent("notebook:1234".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
