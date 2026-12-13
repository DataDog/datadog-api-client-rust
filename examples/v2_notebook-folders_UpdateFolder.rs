// Update a notebook folder returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_notebook_folders::NotebookFoldersAPI;
use datadog_api_client::datadogV2::model::FolderType;
use datadog_api_client::datadogV2::model::FolderUpdateAttributes;
use datadog_api_client::datadogV2::model::FolderUpdateData;
use datadog_api_client::datadogV2::model::FolderUpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "folder" in the system
    let folder_data_id =
        uuid::Uuid::parse_str(&std::env::var("FOLDER_DATA_ID").unwrap()).expect("Invalid UUID");
    let body = FolderUpdateRequest::new(FolderUpdateData::new(
        FolderUpdateAttributes::new()
            .description(Some("Updated by the API BDD suite".to_string()))
            .name("Example-Notebook-Folder".to_string()),
        folder_data_id.clone(),
        FolderType::FOLDERS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.add_folder_item_parent", true);
    configuration.set_unstable_operation_enabled("v2.add_folder_items", true);
    configuration.set_unstable_operation_enabled("v2.create_folder", true);
    configuration.set_unstable_operation_enabled("v2.delete_folder", true);
    configuration.set_unstable_operation_enabled("v2.get_folder", true);
    configuration.set_unstable_operation_enabled("v2.list_folder_items", true);
    configuration.set_unstable_operation_enabled("v2.list_folders", true);
    configuration.set_unstable_operation_enabled("v2.remove_folder_item_parent", true);
    configuration.set_unstable_operation_enabled("v2.remove_folder_items", true);
    configuration.set_unstable_operation_enabled("v2.update_folder", true);
    configuration.set_unstable_operation_enabled("v2.update_folder_item_parent", true);
    let api = NotebookFoldersAPI::with_config(configuration);
    let resp = api.update_folder(folder_data_id.clone(), body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
