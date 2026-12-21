// Detach an item from its parent folder returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_notebooks_folders::NotebooksFoldersAPI;

#[tokio::main]
async fn main() {
    // there is a valid "destination_folder" in the system
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.add_folder_items", true);
    configuration.set_unstable_operation_enabled("v2.create_folder", true);
    configuration.set_unstable_operation_enabled("v2.delete_folder", true);
    configuration.set_unstable_operation_enabled("v2.remove_folder_item_parent", true);
    let api = NotebooksFoldersAPI::with_config(configuration);
    let resp = api.remove_folder_item_parent("folder:".to_string()).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
