// Create an APM metric monitor returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV1::api_monitors::MonitorsAPI;
use datadog_api_client::datadogV1::model::Monitor;
use datadog_api_client::datadogV1::model::MonitorFormulaAndFunctionApmMetricDataSource;
use datadog_api_client::datadogV1::model::MonitorFormulaAndFunctionApmMetricOperationMode;
use datadog_api_client::datadogV1::model::MonitorFormulaAndFunctionApmMetricQueryDefinition;
use datadog_api_client::datadogV1::model::MonitorFormulaAndFunctionApmMetricSpanKind;
use datadog_api_client::datadogV1::model::MonitorFormulaAndFunctionApmMetricStat;
use datadog_api_client::datadogV1::model::MonitorFormulaAndFunctionQueryDefinition;
use datadog_api_client::datadogV1::model::MonitorOptions;
use datadog_api_client::datadogV1::model::MonitorThresholds;
use datadog_api_client::datadogV1::model::MonitorType;

#[tokio::main]
async fn main() {
    let body =
        Monitor::new(r#"formula("query1").rollup("avg").last("5m") > 0.5"#.to_string(), MonitorType::APM_METRIC_ALERT)
            .message("APM metric alert triggered".to_string())
            .name("Example-Monitor".to_string())
            .options(
                MonitorOptions::new()
                    .thresholds(MonitorThresholds::new().critical(0.5 as f64))
                    .variables(
                        vec![
                            MonitorFormulaAndFunctionQueryDefinition::MonitorFormulaAndFunctionApmMetricQueryDefinition(
                                Box::new(
                                    MonitorFormulaAndFunctionApmMetricQueryDefinition::new(
                                        MonitorFormulaAndFunctionApmMetricDataSource::APM_METRICS,
                                        "query1".to_string(),
                                        MonitorFormulaAndFunctionApmMetricStat::LATENCY_P95,
                                    )
                                        .group_by(vec!["operation_name".to_string()])
                                        .operation_mode(MonitorFormulaAndFunctionApmMetricOperationMode::UNION)
                                        .query_filter("env:prod".to_string())
                                        .service("web-store".to_string())
                                        .span_kind(MonitorFormulaAndFunctionApmMetricSpanKind::SERVER),
                                ),
                            )
                        ],
                    ),
            )
            .tags(vec!["test:examplemonitor".to_string(), "env:ci".to_string()]);
    let configuration = datadog::Configuration::new();
    let api = MonitorsAPI::with_config(configuration);
    let resp = api.create_monitor(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
