// Update percentile aggregations returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_metrics::MetricsAPI;
use datadog_api_client::datadogV2::model::MetricPercentileAggregationRequest;
use datadog_api_client::datadogV2::model::MetricPercentileAggregationRequestAttributes;
use datadog_api_client::datadogV2::model::MetricPercentileAggregationRequestData;
use datadog_api_client::datadogV2::model::MetricPercentileAggregationType;

#[tokio::main]
async fn main() {
    let body =
        MetricPercentileAggregationRequest::new(MetricPercentileAggregationRequestData::new(
            MetricPercentileAggregationRequestAttributes::new(true),
            MetricPercentileAggregationType::PERCENTILE_AGGREGATIONS,
        ));
    let configuration = datadog::Configuration::new();
    let api = MetricsAPI::with_config(configuration);
    let resp = api
        .update_metric_percentile_aggregations("metric_name".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
