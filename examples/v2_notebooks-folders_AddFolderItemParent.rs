// Move an item into a notebook folder returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_notebooks_folders::NotebooksFoldersAPI;
use datadog_api_client::datadogV2::model::FolderItemParentAddRequest;
use datadog_api_client::datadogV2::model::FolderResourceIdentifier;
use datadog_api_client::datadogV2::model::FolderType;

#[tokio::main]
async fn main() {
    // there is a valid "destination_folder" in the system there is a valid "folder"
    // in the system
    let folder_data_id =
        uuid::Uuid::parse_str(&std::env::var("FOLDER_DATA_ID").unwrap()).expect("Invalid UUID");
    let body = FolderItemParentAddRequest::new(FolderResourceIdentifier::new(
        folder_data_id.clone(),
        FolderType::FOLDERS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.add_folder_item_parent", true);
    configuration.set_unstable_operation_enabled("v2.create_folder", true);
    configuration.set_unstable_operation_enabled("v2.delete_folder", true);
    let api = NotebooksFoldersAPI::with_config(configuration);
    let resp = api
        .add_folder_item_parent("folder:".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
