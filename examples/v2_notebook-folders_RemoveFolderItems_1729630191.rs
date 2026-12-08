// Remove a nested folder returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_notebook_folders::NotebookFoldersAPI;
use datadog_api_client::datadogV2::model::FolderItemResourceIdentifier;
use datadog_api_client::datadogV2::model::FolderItemsRequest;
use datadog_api_client::datadogV2::model::FolderResourceIdentifier;
use datadog_api_client::datadogV2::model::FolderType;

#[tokio::main]
async fn main() {
    // the "folder" contains the "destination_folder"
    let folder_membership_data_id =
        uuid::Uuid::parse_str(&std::env::var("FOLDER_MEMBERSHIP_DATA_ID").unwrap())
            .expect("Invalid UUID");
    let folder_membership_data_relationships_items_data_0_id =
        std::env::var("FOLDER_MEMBERSHIP_DATA_RELATIONSHIPS_ITEMS_DATA_0_ID").unwrap();
    let body = FolderItemsRequest::new(vec![
        FolderItemResourceIdentifier::FolderResourceIdentifier(Box::new(
            FolderResourceIdentifier::new(
                folder_membership_data_relationships_items_data_0_id.clone(),
                FolderType::FOLDERS,
            ),
        )),
    ]);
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
    let resp = api
        .remove_folder_items(folder_membership_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
