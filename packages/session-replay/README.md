# Session Replay

`datadog-api-client-session-replay`

## Description

Replay sessions, playlists, heatmaps and viewership.

Manage heatmap snapshots for RUM replay sessions. Create, update, delete, and retrieve snapshots to visualize user interactions on specific views.

Create and manage playlists of RUM replay sessions. Organize, categorize, and share collections of replay sessions for analysis and collaboration.

Retrieve segments for RUM replay sessions.
Access session replay data stored in event platform or blob storage.

Track and manage RUM replay session viewership. Monitor who watches replay sessions and maintain watch history for audit and analytics purposes.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-session-replay
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_session_replay::datadogV2::api_rum_replay_heatmaps::RumReplayHeatmapsAPI;
use datadog_api_client_session_replay::datadogV2::api_rum_replay_heatmaps::ListReplayHeatmapSnapshotsOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = RumReplayHeatmapsAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.list_replay_heatmap_snapshots(filter_view_name, ListReplayHeatmapSnapshotsOptionalParams::default()).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
```

See the README of `datadog-api-client-core` for authentication, servers, unstable operations, proxies and retries.

## Author

support@datadoghq.com
