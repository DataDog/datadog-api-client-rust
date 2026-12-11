// Remove a nested folder's parent returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_notebook_folders::NotebookFoldersAPI;

#[tokio::main]
async fn main() {
    // the "folder" contains the "destination_folder"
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
        .remove_folder_item_parent("folder:12345".to_string())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
