# CHANGELOG

## 0.40.0/2026-12-17

### Fixed
* Document cloud configuration read permissions on entity prerequisite endpoints [#2775](https://github.com/DataDog/datadog-api-client-rust/pull/2775)
* Add from and to query parameters to AggregateCases [#2759](https://github.com/DataDog/datadog-api-client-rust/pull/2759)
* Make name optional in APIKeyUpdateAttributes [#2736](https://github.com/DataDog/datadog-api-client-rust/pull/2736)
* Use JSONAPIErrorResponse for 400 and 404 responses on key and token endpoints [#2729](https://github.com/DataDog/datadog-api-client-rust/pull/2729)
* Align API key and service account token request schemas with keys-public [#2728](https://github.com/DataDog/datadog-api-client-rust/pull/2728)
* Document 409 Conflict on CreateRUMApplication [#2703](https://github.com/DataDog/datadog-api-client-rust/pull/2703)
* Update RUM Performance Timeseries docs [#2698](https://github.com/DataDog/datadog-api-client-rust/pull/2698)
* Document more Application Security WAF behaviour as served [#2696](https://github.com/DataDog/datadog-api-client-rust/pull/2696)
* Remove a stray space in the RetentionFilterWithoutAttributes description [#2679](https://github.com/DataDog/datadog-api-client-rust/pull/2679)
* Document 400 on the WAF policy DELETE for Datadog-managed policies [#2678](https://github.com/DataDog/datadog-api-client-rust/pull/2678)
* Remove ListMetricMetadata 5xx responses and qualify omitted metrics [#2677](https://github.com/DataDog/datadog-api-client-rust/pull/2677)
* Publish dem_journey_write on RUM operation strong link writes [#2667](https://github.com/DataDog/datadog-api-client-rust/pull/2667)
* Document 500 and 503 responses for ListMetricMetadata [#2663](https://github.com/DataDog/datadog-api-client-rust/pull/2663)
* Fix x-permission on critical asset operations [#2661](https://github.com/DataDog/datadog-api-client-rust/pull/2661)
* Add recurrence.end and deprecate until in Synthetics downtime response [#2623](https://github.com/DataDog/datadog-api-client-rust/pull/2623)
* Fix validate response organization UUID drift [#2618](https://github.com/DataDog/datadog-api-client-rust/pull/2618)
* Fix inaccurate RUM API descriptions and examples [#2606](https://github.com/DataDog/datadog-api-client-rust/pull/2606)
* Document postmortem attachment cells as Notebooks API cells [#2598](https://github.com/DataDog/datadog-api-client-rust/pull/2598)
* Add per-site On-Call host note to On-Call Paging API intro [#2597](https://github.com/DataDog/datadog-api-client-rust/pull/2597)
* Fix Containers, Container Images and Processes response schemas to match live responses [#2593](https://github.com/DataDog/datadog-api-client-rust/pull/2593)
* Add operation and execution_context RUM retention filter event types [#2590](https://github.com/DataDog/datadog-api-client-rust/pull/2590)
* Document the SIEM Entities permissions of the integration config endpoints [#2576](https://github.com/DataDog/datadog-api-client-rust/pull/2576)
* Use JSONAPIErrorResponse for 429 TooManyRequestsResponse schemas [#2564](https://github.com/DataDog/datadog-api-client-rust/pull/2564)
* Fix OpenAPI spec drift on ListEntityRiskScores [#2549](https://github.com/DataDog/datadog-api-client-rust/pull/2549)
* Fix listSecurityMonitoringRules response drift [#2544](https://github.com/DataDog/datadog-api-client-rust/pull/2544)
* Fix the 403 response schema for feature flag history [#2519](https://github.com/DataDog/datadog-api-client-rust/pull/2519)

### Changed
* Add expiry to AI Gateway model groups [#2767](https://github.com/DataDog/datadog-api-client-rust/pull/2767)
* Document template_id on Work Management Jira and ServiceNow ticket creation [#2715](https://github.com/DataDog/datadog-api-client-rust/pull/2715)
* Update Work Management project settings and automation rules for integration templates [#2714](https://github.com/DataDog/datadog-api-client-rust/pull/2714)
* Document actions permission and remove blocking attribute on CSM Threats agent rules [#2699](https://github.com/DataDog/datadog-api-client-rust/pull/2699)
* Document 404 response of GetRumQuotaConfig [#2697](https://github.com/DataDog/datadog-api-client-rust/pull/2697)
* Document the 10,000-group limit for RUM aggregate group-by [#2689](https://github.com/DataDog/datadog-api-client-rust/pull/2689)
* Allow changing an AI Gateway budget's scope [#2686](https://github.com/DataDog/datadog-api-client-rust/pull/2686)
* [WIF-195] Generate the standard-library-only Go auth/oidc/token package [#2675](https://github.com/DataDog/datadog-api-client-rust/pull/2675)
* Graduate Agent Observability custom evaluator config endpoints to /api/v2 [#2643](https://github.com/DataDog/datadog-api-client-rust/pull/2643)
* Fix arm-api spec drift for ServerlessFunctionCode asset type and SBOM metadata bom-ref [#2640](https://github.com/DataDog/datadog-api-client-rust/pull/2640)
* Type RUM application IDs as UUID [#2628](https://github.com/DataDog/datadog-api-client-rust/pull/2628)
* Add time windows and projection to cost recommendations search [#2612](https://github.com/DataDog/datadog-api-client-rust/pull/2612)
* Document Application Security WAF custom rules, exclusion filters and policies as served [#2558](https://github.com/DataDog/datadog-api-client-rust/pull/2558)
* Mark RUM source maps endpoints as stable and opt-in into pup [#2542](https://github.com/DataDog/datadog-api-client-rust/pull/2542)
* Enable RUM managed archives and retention quotas BDD scenarios [#2541](https://github.com/DataDog/datadog-api-client-rust/pull/2541)
* Uppercase RUM acronym in tags, operationIds and schemas [#2455](https://github.com/DataDog/datadog-api-client-rust/pull/2455)

### Added
* Add dynamic_recipients to Monitor Notification Rule [#2766](https://github.com/DataDog/datadog-api-client-rust/pull/2766)
* Promote team hierarchy members endpoint to general availability [#2764](https://github.com/DataDog/datadog-api-client-rust/pull/2764)
* Add xsiam destination to Observability Pipelines spec [#2763](https://github.com/DataDog/datadog-api-client-rust/pull/2763)
* Add metric tag aggregation rule and estimate endpoints in preview [#2762](https://github.com/DataDog/datadog-api-client-rust/pull/2762)
* Add request header selection to Observability Pipelines HTTP server and OpenTelemetry sources [#2760](https://github.com/DataDog/datadog-api-client-rust/pull/2760)
* Document On-Call team routing transformations [#2758](https://github.com/DataDog/datadog-api-client-rust/pull/2758)
* Add AI Guard filter type to APM retention filters [#2750](https://github.com/DataDog/datadog-api-client-rust/pull/2750)
* Add Preview Fleet Automation configuration policy v2 API [#2747](https://github.com/DataDog/datadog-api-client-rust/pull/2747)
* Add Integration Accounts v2 API for Azure OpenAI [#2742](https://github.com/DataDog/datadog-api-client-rust/pull/2742)
* Document recommendation in the deployment gate evaluation result [#2741](https://github.com/DataDog/datadog-api-client-rust/pull/2741)
* Document hosts resource in APIKeyResponseIncludedItem [#2735](https://github.com/DataDog/datadog-api-client-rust/pull/2735)
* Add Telemetry Quotas API in Preview [#2727](https://github.com/DataDog/datadog-api-client-rust/pull/2727)
* Add Application Security API data scanner endpoints in Preview [#2722](https://github.com/DataDog/datadog-api-client-rust/pull/2722)
* Move Entity Risks /contributors endpoint into preview [#2721](https://github.com/DataDog/datadog-api-client-rust/pull/2721)
* publish saved-filter archive API [#2720](https://github.com/DataDog/datadog-api-client-rust/pull/2720)
* Add attributes on work item create and sync insight and custom attribute enums [#2719](https://github.com/DataDog/datadog-api-client-rust/pull/2719)
* Add Integration Accounts v2 API for OpenAI Audit Logs [#2717](https://github.com/DataDog/datadog-api-client-rust/pull/2717)
* Add GeoIP processing configuration endpoints [#2711](https://github.com/DataDog/datadog-api-client-rust/pull/2711)
* Add the get remediation group endpoint as unstable [#2702](https://github.com/DataDog/datadog-api-client-rust/pull/2702)
* Document root causes in the deployment gate evaluation result [#2701](https://github.com/DataDog/datadog-api-client-rust/pull/2701)
* Make Event Pipelines API public with BDD scenarios [#2693](https://github.com/DataDog/datadog-api-client-rust/pull/2693)
* Add AI Gateway budget restriction policies and private usage [#2691](https://github.com/DataDog/datadog-api-client-rust/pull/2691)
* Add default_work_type_id to Work Management project schemas [#2683](https://github.com/DataDog/datadog-api-client-rust/pull/2683)
* Declare work item fields, timeline content and statuses endpoint [#2682](https://github.com/DataDog/datadog-api-client-rust/pull/2682)
* Add intake mapping workload capabilities and AWS intake mapping update endpoint [#2681](https://github.com/DataDog/datadog-api-client-rust/pull/2681)
* Add Code Security to the Sensitive Data Scanner target group routes [#2672](https://github.com/DataDog/datadog-api-client-rust/pull/2672)
* Publish the Bits Security Analyst situational knowledge API [#2666](https://github.com/DataDog/datadog-api-client-rust/pull/2666)
* Publish the Bits Security Analyst skills API [#2665](https://github.com/DataDog/datadog-api-client-rust/pull/2665)
* Publish the Bits Security Analyst global knowledge API [#2664](https://github.com/DataDog/datadog-api-client-rust/pull/2664)
* Add retirement_date to AI Gateway model metadata [#2660](https://github.com/DataDog/datadog-api-client-rust/pull/2660)
* Promote list and get On-Call teams operations to public [#2656](https://github.com/DataDog/datadog-api-client-rust/pull/2656)
* Add fallback status codes to AI Gateway routing rules [#2655](https://github.com/DataDog/datadog-api-client-rust/pull/2655)
* Add AWS managed policy validation endpoint [#2654](https://github.com/DataDog/datadog-api-client-rust/pull/2654)
* Add metadata to LLMObsSpanEvaluationMetric [#2652](https://github.com/DataDog/datadog-api-client-rust/pull/2652)
* Add intake mapping workload capabilities and AWS intake mapping update endpoint [#2651](https://github.com/DataDog/datadog-api-client-rust/pull/2651)
* New endpoints for finding notification rules [#2650](https://github.com/DataDog/datadog-api-client-rust/pull/2650)
* Add the cost recommendations aggregate endpoint [#2645](https://github.com/DataDog/datadog-api-client-rust/pull/2645)
* Add Create a saved filter and List saved filters endpoints [#2635](https://github.com/DataDog/datadog-api-client-rust/pull/2635)
* Add optional UI rendering metadata for Observability Pipelines [#2633](https://github.com/DataDog/datadog-api-client-rust/pull/2633)
* Add the GPU Benchmarks API in Preview [#2627](https://github.com/DataDog/datadog-api-client-rust/pull/2627)
* Add assertVideoPlaying as a new Synthetics browser step type [#2619](https://github.com/DataDog/datadog-api-client-rust/pull/2619)
* Add cloud_run_job and cloud_run_worker_pool to GCP monitored resource types [#2617](https://github.com/DataDog/datadog-api-client-rust/pull/2617)
* Add log coverage to Cloud SIEM batch migration resources [#2614](https://github.com/DataDog/datadog-api-client-rust/pull/2614)
* Update documentation for Observability Pipelines CrowdStrike FDR visibility timeout setting [#2611](https://github.com/DataDog/datadog-api-client-rust/pull/2611)
* Add new attributes to Bits Security Analyst investigations [#2609](https://github.com/DataDog/datadog-api-client-rust/pull/2609)
* Generate Pup action execution policy commands [#2605](https://github.com/DataDog/datadog-api-client-rust/pull/2605)
* Add periodic Kubernetes cluster autoscaling recommendations to public SDKs [#2604](https://github.com/DataDog/datadog-api-client-rust/pull/2604)
* Add run_as to v2 downtime create/update and return it as user principals [#2599](https://github.com/DataDog/datadog-api-client-rust/pull/2599)
* Document variants and Terraform attribution on feature flag updates [#2594](https://github.com/DataDog/datadog-api-client-rust/pull/2594)
* Add Terraform ownership status to Feature Flags environment responses [#2588](https://github.com/DataDog/datadog-api-client-rust/pull/2588)
* Add bundle_config.enabled to Monitor Notification Rule [#2585](https://github.com/DataDog/datadog-api-client-rust/pull/2585)
* Publish stable RUM session timeseries API with Code Exec and Pup [#2578](https://github.com/DataDog/datadog-api-client-rust/pull/2578)
* Promote the RUM retention filter suggestions API from private to public [#2559](https://github.com/DataDog/datadog-api-client-rust/pull/2559)
* Add AI Guard to the Sensitive Data Scanner target group routes [#2543](https://github.com/DataDog/datadog-api-client-rust/pull/2543)
* Document generated metrics in the Get a list of metrics response [#2528](https://github.com/DataDog/datadog-api-client-rust/pull/2528)
* Add score direction to Agent Observability experiment metrics [#2508](https://github.com/DataDog/datadog-api-client-rust/pull/2508)
* Add Integration Accounts v2 API for OpenAI Model Inference [#2497](https://github.com/DataDog/datadog-api-client-rust/pull/2497)
* Add Integration Accounts v2 API for OpenAI Usage and Costs [#2496](https://github.com/DataDog/datadog-api-client-rust/pull/2496)
* Add ListMetricMetadata endpoint GET /api/v2/metrics/metadata as a preview [#2475](https://github.com/DataDog/datadog-api-client-rust/pull/2475)
* Add Bits Security Analyst investigation create endpoint [#2463](https://github.com/DataDog/datadog-api-client-rust/pull/2463)
* Add bits_deployment_analysis Deployment Gates rule type [#2426](https://github.com/DataDog/datadog-api-client-rust/pull/2426)
* Add project_filter_configs to v2 GCP API [#2396](https://github.com/DataDog/datadog-api-client-rust/pull/2396)
* Document Feature Flag updates and approvals [#2389](https://github.com/DataDog/datadog-api-client-rust/pull/2389)

### Removed
* Remove retired Usage Metering hourly and custom reports endpoints [#2732](https://github.com/DataDog/datadog-api-client-rust/pull/2732)
* Remove deprecated Change Management API [#2638](https://github.com/DataDog/datadog-api-client-rust/pull/2638)

### Deprecated
* Move the sunset of the legacy Workload Protection agent rule read endpoints to 2026-12-16 [#2653](https://github.com/DataDog/datadog-api-client-rust/pull/2653)
* Retain deprecated per-run alerting fields and document enablement [#2622](https://github.com/DataDog/datadog-api-client-rust/pull/2622)

## 0.39.0/2026-12-08

### Fixed
* Support AWS and Azure execution policy models [#2584](https://github.com/DataDog/datadog-api-client-rust/pull/2584)
* Allow implicit set keys in UpdateDatastoreItem item_changes [#2580](https://github.com/DataDog/datadog-api-client-rust/pull/2580)
* Correct IoC Explorer error response schemas [#2574](https://github.com/DataDog/datadog-api-client-rust/pull/2574)
* Clarify scan-size estimation in the Archive Search overview [#2572](https://github.com/DataDog/datadog-api-client-rust/pull/2572)
* Clarify scan-size estimation for Create an Archive Search [#2571](https://github.com/DataDog/datadog-api-client-rust/pull/2571)
* Match postmortem template timestamp fields to the API response [#2570](https://github.com/DataDog/datadog-api-client-rust/pull/2570)
* Fix advertised Journey API permissions [#2569](https://github.com/DataDog/datadog-api-client-rust/pull/2569)
* CCM Align budget identifiers and nested anomaly validation [#2548](https://github.com/DataDog/datadog-api-client-rust/pull/2548)
* Enable RUM teams ownership BDD scenarios and drop unreachable batch 409 [#2538](https://github.com/DataDog/datadog-api-client-rust/pull/2538)
* Document type measure for RUM aggregate sort and same type computes [#2534](https://github.com/DataDog/datadog-api-client-rust/pull/2534)
* Document permissions for Workload Protection agent rule and policy endpoints [#2512](https://github.com/DataDog/datadog-api-client-rust/pull/2512)
* Document historical job definition fields returned by SIEM historical jobs API [#2510](https://github.com/DataDog/datadog-api-client-rust/pull/2510)
* Add hasCase and cases to security signal triage update response [#2509](https://github.com/DataDog/datadog-api-client-rust/pull/2509)
* Fix Cloud Cost Management commitments response schemas [#2507](https://github.com/DataDog/datadog-api-client-rust/pull/2507)
* Improve token descriptions for Claude Compliance, ChatGPT Enterprise, and OpenAI Codex [#2504](https://github.com/DataDog/datadog-api-client-rust/pull/2504)
* Document permissions on Product Analytics audience operations [#2503](https://github.com/DataDog/datadog-api-client-rust/pull/2503)
* Fix Work Management API permission metadata [#2492](https://github.com/DataDog/datadog-api-client-rust/pull/2492)
* Document extra fields in cost recommendations [#2491](https://github.com/DataDog/datadog-api-client-rust/pull/2491)
* Add RUM API permissions for operation strong links and sdk remote config [#2481](https://github.com/DataDog/datadog-api-client-rust/pull/2481)
* Document RUM retention filter metadata and undo created filters in BDD tests [#2479](https://github.com/DataDog/datadog-api-client-rust/pull/2479)
* Mark metric volume attributes as nullable in ListVolumesByMetricName [#2472](https://github.com/DataDog/datadog-api-client-rust/pull/2472)
* Fix CSM Threats agent rule error response schemas [#2471](https://github.com/DataDog/datadog-api-client-rust/pull/2471)
* Document QueryAggregatedLongTasks input bounds and response types [#2469](https://github.com/DataDog/datadog-api-client-rust/pull/2469)
* Document QueryAggregatedWaterfall input bounds and response caps [#2468](https://github.com/DataDog/datadog-api-client-rust/pull/2468)
* Document rum-query insight criteria bounds [#2458](https://github.com/DataDog/datadog-api-client-rust/pull/2458)
* Fix 400 and 404 error schemas for Integration Accounts v2 APIs [#2453](https://github.com/DataDog/datadog-api-client-rust/pull/2453)
* Document Custom Costs ai_provider, preview reason and error format [#2447](https://github.com/DataDog/datadog-api-client-rust/pull/2447)
* Allow null fields in the GetMetricMetadata response [#2443](https://github.com/DataDog/datadog-api-client-rust/pull/2443)
* Document the required Seats API user access scope [#2441](https://github.com/DataDog/datadog-api-client-rust/pull/2441)
* Align Tag Rules API documentation with backend behavior [#2422](https://github.com/DataDog/datadog-api-client-rust/pull/2422)
* Use a valid PNG in status page image examples [#2416](https://github.com/DataDog/datadog-api-client-rust/pull/2416)
* Add missing fields to OCI tenancy config response schema [#2392](https://github.com/DataDog/datadog-api-client-rust/pull/2392)
* Document 409 Conflict response on Logs Pipelines write endpoints [#2390](https://github.com/DataDog/datadog-api-client-rust/pull/2390)
* Document cost onboarding fields and fix timestamp and query schemas [#2380](https://github.com/DataDog/datadog-api-client-rust/pull/2380)
* Correct Observability Pipelines schema drift [#2353](https://github.com/DataDog/datadog-api-client-rust/pull/2353)
* Fix On-Call notification channel response metadata [#2350](https://github.com/DataDog/datadog-api-client-rust/pull/2350)
* Fix GetBudget error response schema to JSONAPI errors [#2343](https://github.com/DataDog/datadog-api-client-rust/pull/2343)
* Fix rum-audience-management spec drift against service behavior [#2340](https://github.com/DataDog/datadog-api-client-rust/pull/2340)
* Fix GetCommitments CommitmentList response schema [#2336](https://github.com/DataDog/datadog-api-client-rust/pull/2336)
* Fix LLM Obs custom evaluator provider names and add deterministic provider [#2328](https://github.com/DataDog/datadog-api-client-rust/pull/2328)
* Fix request examples and document request validation for cost recommendations search [#2327](https://github.com/DataDog/datadog-api-client-rust/pull/2327)
* Document RUM-based metrics API behavior and constraints [#2319](https://github.com/DataDog/datadog-api-client-rust/pull/2319)
* Fix Feature Flags variant request and response schemas [#2317](https://github.com/DataDog/datadog-api-client-rust/pull/2317)
* Document errors and page size limits for cost recommendations search [#2310](https://github.com/DataDog/datadog-api-client-rust/pull/2310)
* Document RUM applications, events and aggregate endpoints [#2304](https://github.com/DataDog/datadog-api-client-rust/pull/2304)
* Use WIF URLs for cloud authentication mappings [#2300](https://github.com/DataDog/datadog-api-client-rust/pull/2300)
* Align RUM operations spec with responses [#2295](https://github.com/DataDog/datadog-api-client-rust/pull/2295)
* Do not default metric aggregation in API clients [#2294](https://github.com/DataDog/datadog-api-client-rust/pull/2294)
* Fix GetTraceByID include_fields example to use resource instead of resource_name [#2288](https://github.com/DataDog/datadog-api-client-rust/pull/2288)
* Fix static analysis analyze request and custom rule response spec drift [#2285](https://github.com/DataDog/datadog-api-client-rust/pull/2285)
* Align RUM applications and events spec with responses [#2280](https://github.com/DataDog/datadog-api-client-rust/pull/2280)
* Document sourcemaps symbol_type and debug_id lookup [#2277](https://github.com/DataDog/datadog-api-client-rust/pull/2277)
* Add missing Org Connection connection types to API specs  [#2275](https://github.com/DataDog/datadog-api-client-rust/pull/2275)
* Document role template permission relationship in List Role Templates API  [#2273](https://github.com/DataDog/datadog-api-client-rust/pull/2273)
* Document Processes API time window, retention, and filter semantics [#2259](https://github.com/DataDog/datadog-api-client-rust/pull/2259)
* Fix NDM listdevices response spec drift [#2253](https://github.com/DataDog/datadog-api-client-rust/pull/2253)
* Correct logs search maximum page size to 5000 [#2246](https://github.com/DataDog/datadog-api-client-rust/pull/2246)
* Document missing response fields for the v1 Query timeseries points endpoint [#2245](https://github.com/DataDog/datadog-api-client-rust/pull/2245)
* Document requestId in v1 logs search responses [#2237](https://github.com/DataDog/datadog-api-client-rust/pull/2237)
* Validate all source map response kinds with exclusive variants [#2230](https://github.com/DataDog/datadog-api-client-rust/pull/2230)
* Accept WASM and Portable PDB source map kinds [#2229](https://github.com/DataDog/datadog-api-client-rust/pull/2229)
* Remove discriminator and anyOf usage [#2222](https://github.com/DataDog/datadog-api-client-rust/pull/2222)
* Fix documented permissions for AWS CCM config mutations [#2219](https://github.com/DataDog/datadog-api-client-rust/pull/2219)

### Added
* Add results_url to the Archive Search response [#2577](https://github.com/DataDog/datadog-api-client-rust/pull/2577)
* Document the lifecycle include of the error tracking issue API [#2567](https://github.com/DataDog/datadog-api-client-rust/pull/2567)
* Document the cloud VM grouping definition in the search remediation groups endpoint [#2565](https://github.com/DataDog/datadog-api-client-rust/pull/2565)
* Document Deployment Gates rule evidence fields and ignore internal request fields [#2556](https://github.com/DataDog/datadog-api-client-rust/pull/2556)
* Add Code Security IaC custom rules Public API [#2555](https://github.com/DataDog/datadog-api-client-rust/pull/2555)
* Add preview Custom OIDC intake mapping APIs [#2553](https://github.com/DataDog/datadog-api-client-rust/pull/2553)
* Add `cud_metadata_config` to Google Cloud Usage Cost config create and update requests [#2550](https://github.com/DataDog/datadog-api-client-rust/pull/2550)
* Document insights on Case Management work item create and read [#2545](https://github.com/DataDog/datadog-api-client-rust/pull/2545)
* Add subject authorization settings to Feature Flag environments [#2529](https://github.com/DataDog/datadog-api-client-rust/pull/2529)
* Add AI Gateway model update and delete endpoints that take the canonical ID as a query parameter [#2527](https://github.com/DataDog/datadog-api-client-rust/pull/2527)
* Remove the cloud VM grouping definition and document owners in the search remediation groups docs [#2518](https://github.com/DataDog/datadog-api-client-rust/pull/2518)
* Add AI Gateway model pricing endpoints that take the canonical ID as a query parameter [#2517](https://github.com/DataDog/datadog-api-client-rust/pull/2517)
* Mark Deployment Gates API endpoints as stable [#2514](https://github.com/DataDog/datadog-api-client-rust/pull/2514)
* Add pagination to the Agent Health issues API and promote it to general availability [#2513](https://github.com/DataDog/datadog-api-client-rust/pull/2513)
* Add Integration Accounts v2 API for GitHub Costs [#2505](https://github.com/DataDog/datadog-api-client-rust/pull/2505)
* Document rate-limit headers on the shared 429 responses [#2502](https://github.com/DataDog/datadog-api-client-rust/pull/2502)
* Add the search remediation groups endpoint as unstable [#2495](https://github.com/DataDog/datadog-api-client-rust/pull/2495)
* Document denied_environments in the saved-filter 403 [#2489](https://github.com/DataDog/datadog-api-client-rust/pull/2489)
* Add Model Lab project owner endpoints [#2487](https://github.com/DataDog/datadog-api-client-rust/pull/2487)
* Add VRL sample and DD logs route name [#2486](https://github.com/DataDog/datadog-api-client-rust/pull/2486)
* Add CrowdStrike FDR source to Observability Pipelines [#2485](https://github.com/DataDog/datadog-api-client-rust/pull/2485)
* Add platform_settings.snowflake.warehouse to data quality monitor options [#2484](https://github.com/DataDog/datadog-api-client-rust/pull/2484)
* Add Integration Accounts v2 API for Anthropic Usage and Costs [#2482](https://github.com/DataDog/datadog-api-client-rust/pull/2482)
* Add optional color palette to scatterplot widget definition [#2480](https://github.com/DataDog/datadog-api-client-rust/pull/2480)
* Publish HCP Terraform persona mapping API [#2477](https://github.com/DataDog/datadog-api-client-rust/pull/2477)
* Add run_as to v2 downtime create/update and return it as user principals [#2476](https://github.com/DataDog/datadog-api-client-rust/pull/2476)
* Add name to Observability Pipelines parse_grok include-based rules [#2474](https://github.com/DataDog/datadog-api-client-rust/pull/2474)
* [WIF-175] Generate Go custom OIDC auth package [#2473](https://github.com/DataDog/datadog-api-client-rust/pull/2473)
* Document bucketing_mode on feature flag responses [#2470](https://github.com/DataDog/datadog-api-client-rust/pull/2470)
* Add the bandit writes, lifecycle and policy history to the Experiments API [#2467](https://github.com/DataDog/datadog-api-client-rust/pull/2467)
* Document rate-limit headers on the shared 429 responses [#2466](https://github.com/DataDog/datadog-api-client-rust/pull/2466)
* Expose EVSI forecast context in experiment results [#2457](https://github.com/DataDog/datadog-api-client-rust/pull/2457)
* Add Integration Accounts v2 API for Claude Compliance [#2454](https://github.com/DataDog/datadog-api-client-rust/pull/2454)
* Add user outreach policy endpoints to the Bits Security Analyst API [#2452](https://github.com/DataDog/datadog-api-client-rust/pull/2452)
* Add AWS IAM Identity Center entity context sync configurations [#2450](https://github.com/DataDog/datadog-api-client-rust/pull/2450)
* Add Integration Accounts v2 API for CoreWeave [#2449](https://github.com/DataDog/datadog-api-client-rust/pull/2449)
* Align the Agent Health issues list response schema with the implementation [#2445](https://github.com/DataDog/datadog-api-client-rust/pull/2445)
* Add AI Gateway capture override permissions and hidden preview metadata [#2442](https://github.com/DataDog/datadog-api-client-rust/pull/2442)
* Document mute fields in List indicators of compromise response [#2435](https://github.com/DataDog/datadog-api-client-rust/pull/2435)
* Document AI Gateway policy visibility and safe membership updates [#2434](https://github.com/DataDog/datadog-api-client-rust/pull/2434)
* Document AI Gateway budget, provider, and model catalog fields [#2433](https://github.com/DataDog/datadog-api-client-rust/pull/2433)
* Add aastra job status and job duration fields to data-jobs monitor queries [#2430](https://github.com/DataDog/datadog-api-client-rust/pull/2430)
* Document the SnoozeIssue preview endpoint for Error Tracking [#2428](https://github.com/DataDog/datadog-api-client-rust/pull/2428)
* Add the bandit reads to the Experiments API [#2424](https://github.com/DataDog/datadog-api-client-rust/pull/2424)
* Add per-flag coverage to Code Coverage summary responses [#2423](https://github.com/DataDog/datadog-api-client-rust/pull/2423)
* Add Sensitive Data Scanner group endpoints for LLM Observability [#2420](https://github.com/DataDog/datadog-api-client-rust/pull/2420)
* Add missing AI Gateway model operations [#2418](https://github.com/DataDog/datadog-api-client-rust/pull/2418)
* Document oversized metric tag configuration errors [#2415](https://github.com/DataDog/datadog-api-client-rust/pull/2415)
* Add dashboard archived_at timestamp to schema [#2414](https://github.com/DataDog/datadog-api-client-rust/pull/2414)
* Register data product ownership routes privately [#2409](https://github.com/DataDog/datadog-api-client-rust/pull/2409)
* Document min_cluster_size on LLM Observability topic discovery configs [#2408](https://github.com/DataDog/datadog-api-client-rust/pull/2408)
* Add workload_hardening to security monitoring rule types [#2406](https://github.com/DataDog/datadog-api-client-rust/pull/2406)
* Add POST /api/v2/on-call/pages/page_id/comments endpoint [#2402](https://github.com/DataDog/datadog-api-client-rust/pull/2402)
* Accept native histogram types in metric tag configurations [#2401](https://github.com/DataDog/datadog-api-client-rust/pull/2401)
* Expose Error Tracking usage in the billable summary [#2400](https://github.com/DataDog/datadog-api-client-rust/pull/2400)
* Add experiment holdouts to the Experiments API [#2398](https://github.com/DataDog/datadog-api-client-rust/pull/2398)
* Add the LLM Observability data source to monitor formula queries [#2397](https://github.com/DataDog/datadog-api-client-rust/pull/2397)
* Add Integration Accounts v2 API for OpenAI Codex [#2395](https://github.com/DataDog/datadog-api-client-rust/pull/2395)
* Add Integration Accounts v2 API for ChatGPT Enterprise [#2394](https://github.com/DataDog/datadog-api-client-rust/pull/2394)
* Add Integration Accounts v2 API for Nebius Cloud [#2386](https://github.com/DataDog/datadog-api-client-rust/pull/2386)
* Add endpoint to delete a Product Analytics user profile [#2385](https://github.com/DataDog/datadog-api-client-rust/pull/2385)
* Document create-only usage quotas [#2381](https://github.com/DataDog/datadog-api-client-rust/pull/2381)
* Add AI Gateway route permissions and safe editing [#2377](https://github.com/DataDog/datadog-api-client-rust/pull/2377)
* Add Update Custom Costs file endpoint [#2375](https://github.com/DataDog/datadog-api-client-rust/pull/2375)
* Add Agent Health issues list and get endpoints [#2374](https://github.com/DataDog/datadog-api-client-rust/pull/2374)
* Document extra_tags in the AI Guard evaluate response [#2372](https://github.com/DataDog/datadog-api-client-rust/pull/2372)
* Document anomaly_detection and end_to_end_acknowledgements in Observability Pipelines config [#2369](https://github.com/DataDog/datadog-api-client-rust/pull/2369)
* Generate pup commands for security findings triage endpoints [#2368](https://github.com/DataDog/datadog-api-client-rust/pull/2368)
* Add GitHub Action Connection support [#2367](https://github.com/DataDog/datadog-api-client-rust/pull/2367)
* Publish usage quota lookup and include_descendants access control [#2366](https://github.com/DataDog/datadog-api-client-rust/pull/2366)
* Add aastra job status and job duration fields to data-jobs monitor queries [#2364](https://github.com/DataDog/datadog-api-client-rust/pull/2364)
* Point metrics API docs to the bulk list endpoint and fix parameter docs [#2363](https://github.com/DataDog/datadog-api-client-rust/pull/2363)
* Align status page attributes with API responses [#2358](https://github.com/DataDog/datadog-api-client-rust/pull/2358)
* Add preview Custom OIDC provider and persona mapping APIs [#2357](https://github.com/DataDog/datadog-api-client-rust/pull/2357)
* Status Pages - Private pages API spec [#2356](https://github.com/DataDog/datadog-api-client-rust/pull/2356)
* Publish Managed Archives API documentation [#2355](https://github.com/DataDog/datadog-api-client-rust/pull/2355)
* Add AWS Secrets Manager support to Action Platform connections [#2354](https://github.com/DataDog/datadog-api-client-rust/pull/2354)
* Add buffer options to Observability Pipelines datadog_metrics destination [#2352](https://github.com/DataDog/datadog-api-client-rust/pull/2352)
* Add Bits AI Security Analyst investigations endpoints [#2351](https://github.com/DataDog/datadog-api-client-rust/pull/2351)
* Add Heatgrid label formatting to dashboard OpenAPI spec [#2346](https://github.com/DataDog/datadog-api-client-rust/pull/2346)
* Document Gateway provider permissions and saved restricted selections [#2342](https://github.com/DataDog/datadog-api-client-rust/pull/2342)
* Make the AI Gateway configuration API public in Preview [#2341](https://github.com/DataDog/datadog-api-client-rust/pull/2341)
* Add metric formula and function variable type for monitors [#2338](https://github.com/DataDog/datadog-api-client-rust/pull/2338)
* Add rule_options to Monitor Notification Rule [#2333](https://github.com/DataDog/datadog-api-client-rust/pull/2333)
* Add ai_provider to Custom Costs files [#2332](https://github.com/DataDog/datadog-api-client-rust/pull/2332)
* Add customizable_content to On-Call Slack routing rule action [#2324](https://github.com/DataDog/datadog-api-client-rust/pull/2324)
* Add AWS cloud authentication intake mapping endpoints [#2323](https://github.com/DataDog/datadog-api-client-rust/pull/2323)
* Add resource_type_tag_filters to AWS metrics config [#2322](https://github.com/DataDog/datadog-api-client-rust/pull/2322)
* Add Feature Flags change history list and CSV export endpoints [#2316](https://github.com/DataDog/datadog-api-client-rust/pull/2316)
* Clarify monthly usage attribution month restriction [#2315](https://github.com/DataDog/datadog-api-client-rust/pull/2315)
* Make rule version history endpoints GA [#2312](https://github.com/DataDog/datadog-api-client-rust/pull/2312)
* Add Slack support to Execution Policy API [#2309](https://github.com/DataDog/datadog-api-client-rust/pull/2309)
* Add Cloud SIEM rule proposal endpoints as unstable [#2306](https://github.com/DataDog/datadog-api-client-rust/pull/2306)
* Add monitor notification rules write permission definition [#2303](https://github.com/DataDog/datadog-api-client-rust/pull/2303)
* Add Custom Topology Map Widget [#2302](https://github.com/DataDog/datadog-api-client-rust/pull/2302)
* Add visualization_layout to status page attributes [#2301](https://github.com/DataDog/datadog-api-client-rust/pull/2301)
* Add recovery deadline and deletion slots to data deletion requests [#2299](https://github.com/DataDog/datadog-api-client-rust/pull/2299)
* Add tag indexing rule exemption update endpoint [#2298](https://github.com/DataDog/datadog-api-client-rust/pull/2298)
* Add Journey Paths widget definition [#2297](https://github.com/DataDog/datadog-api-client-rust/pull/2297)
* Add POST /api/v2/on-call/pages/page_id/reroute endpoint [#2293](https://github.com/DataDog/datadog-api-client-rust/pull/2293)
* Add rss_enabled to status page attributes [#2290](https://github.com/DataDog/datadog-api-client-rust/pull/2290)
* Document AI Guard evaluation API [#2289](https://github.com/DataDog/datadog-api-client-rust/pull/2289)
* Add users and role assignments includes to ListIncidentResponders [#2287](https://github.com/DataDog/datadog-api-client-rust/pull/2287)
* Document tags field on update feature flag endpoint [#2284](https://github.com/DataDog/datadog-api-client-rust/pull/2284)
* Publish temporary AI-credit grant request APIs in preview [#2283](https://github.com/DataDog/datadog-api-client-rust/pull/2283)
* Add failure reason to historical job responses [#2282](https://github.com/DataDog/datadog-api-client-rust/pull/2282)
* Add tag indexing rule exemptions list endpoint [#2281](https://github.com/DataDog/datadog-api-client-rust/pull/2281)
* Add List, Cancel and Rehydrate Archive Search endpoints to the public API [#2279](https://github.com/DataDog/datadog-api-client-rust/pull/2279)
* Add create_default_retention_filters to RUM application creation and document its 201 response [#2276](https://github.com/DataDog/datadog-api-client-rust/pull/2276)
* Document team count in Update a Role API responses [#2272](https://github.com/DataDog/datadog-api-client-rust/pull/2272)
* Add on-call GET pages endpoints [#2270](https://github.com/DataDog/datadog-api-client-rust/pull/2270)
* Add ingestion_mode to ADX destination [#2269](https://github.com/DataDog/datadog-api-client-rust/pull/2269)
* Expose recommended Sensitive Data Scanner suppressions [#2268](https://github.com/DataDog/datadog-api-client-rust/pull/2268)
* Add samples to the Get error tracking issue endpoint [#2263](https://github.com/DataDog/datadog-api-client-rust/pull/2263)
* Update team hierarchy members endpoint to preview [#2257](https://github.com/DataDog/datadog-api-client-rust/pull/2257)
* Add list escalation policies endpoint [#2256](https://github.com/DataDog/datadog-api-client-rust/pull/2256)
* Add spike protection processor to Observability Pipelines [#2252](https://github.com/DataDog/datadog-api-client-rust/pull/2252)
* Add collect_service_quotas to AWS metrics config [#2249](https://github.com/DataDog/datadog-api-client-rust/pull/2249)
* Add missing Teams response fields and pagination metadata [#2243](https://github.com/DataDog/datadog-api-client-rust/pull/2243)
* publish PATCH saved filter API [#2236](https://github.com/DataDog/datadog-api-client-rust/pull/2236)
* Add ServiceNow to Teams sync and team connections [#2235](https://github.com/DataDog/datadog-api-client-rust/pull/2235)
* document agent health host issues endpoint [#2234](https://github.com/DataDog/datadog-api-client-rust/pull/2234)
* Add missing Amazon OpenSearch destination fields [#2233](https://github.com/DataDog/datadog-api-client-rust/pull/2233)
* Add executable and identifying_tags to process summary attributes [#2232](https://github.com/DataDog/datadog-api-client-rust/pull/2232)
* Add Integration Accounts v2 API for Temporal Cloud OpenMetrics [#2231](https://github.com/DataDog/datadog-api-client-rust/pull/2231)
* Promote usage quota pending limits to public unstable [#2225](https://github.com/DataDog/datadog-api-client-rust/pull/2225)
* Publish derived metrics API documentation [#2224](https://github.com/DataDog/datadog-api-client-rust/pull/2224)
* Add Cloud SIEM batch migration endpoints as unstable [#2220](https://github.com/DataDog/datadog-api-client-rust/pull/2220)
* Scope Scorecards Outcomes Test And Document Pagination [#2218](https://github.com/DataDog/datadog-api-client-rust/pull/2218)
* Document ListLLMObsPatternsTemplates endpoint [#2217](https://github.com/DataDog/datadog-api-client-rust/pull/2217)
* Add team hierarchy members endpoint [#2216](https://github.com/DataDog/datadog-api-client-rust/pull/2216)
* Add impact fields to tag indexing rule exemptions [#2215](https://github.com/DataDog/datadog-api-client-rust/pull/2215)
* publish GetSavedFilter [#2214](https://github.com/DataDog/datadog-api-client-rust/pull/2214)
* Add experiment protocol lifecycle operations [#2209](https://github.com/DataDog/datadog-api-client-rust/pull/2209)
* Allow network device flows in dashboard formula queries [#2208](https://github.com/DataDog/datadog-api-client-rust/pull/2208)
* Add Feature Flag list filters and pagination details [#2207](https://github.com/DataDog/datadog-api-client-rust/pull/2207)
* Add generated metric aggregation option to Observability Pipelines [#2201](https://github.com/DataDog/datadog-api-client-rust/pull/2201)
* Document debug ID lookup for JavaScript source maps [#2200](https://github.com/DataDog/datadog-api-client-rust/pull/2200)
* Add azure_data_explorer destination to Observability Pipelines spec [#2195](https://github.com/DataDog/datadog-api-client-rust/pull/2195)
* Add SQL rule fields to security monitoring rule queries [#2186](https://github.com/DataDog/datadog-api-client-rust/pull/2186)
* Add on-call endpoints for overrides to the spec [#2180](https://github.com/DataDog/datadog-api-client-rust/pull/2180)
* Add Org Groups endpoints to add and remove org group memberships [#2178](https://github.com/DataDog/datadog-api-client-rust/pull/2178)

### Changed
* Make RUM Teams Ownership endpoints stable and opt into pup [#2535](https://github.com/DataDog/datadog-api-client-rust/pull/2535)
* Clarify that Fleet Automation deployment file_path is relative to the Agent config directory [#2516](https://github.com/DataDog/datadog-api-client-rust/pull/2516)
* Document missing AI Gateway control plane fields [#2515](https://github.com/DataDog/datadog-api-client-rust/pull/2515)
* Document all-environment deployment gate API contract [#2506](https://github.com/DataDog/datadog-api-client-rust/pull/2506)
* Improve Synthetics Code Execution discovery and search documentation  [#2494](https://github.com/DataDog/datadog-api-client-rust/pull/2494)
* Declare historical metrics config write scope and release historical metrics endpoints [#2483](https://github.com/DataDog/datadog-api-client-rust/pull/2483)
* Document external annotation attribution [#2440](https://github.com/DataDog/datadog-api-client-rust/pull/2440)
* Document classified tier rules for AI Gateway routing rules [#2421](https://github.com/DataDog/datadog-api-client-rust/pull/2421)
* Expose monthly resource usage in the public API [#2399](https://github.com/DataDog/datadog-api-client-rust/pull/2399)
* Document estimate error responses and tag configuration 404 messages [#2391](https://github.com/DataDog/datadog-api-client-rust/pull/2391)
* Document the metric name filter length limit on the list metrics endpoint [#2383](https://github.com/DataDog/datadog-api-client-rust/pull/2383)
* Document tag indexing rule limits [#2365](https://github.com/DataDog/datadog-api-client-rust/pull/2365)
* Document environment privacy settings and update behavior [#2359](https://github.com/DataDog/datadog-api-client-rust/pull/2359)
* Remove preview notes from tag indexing rules endpoints [#2329](https://github.com/DataDog/datadog-api-client-rust/pull/2329)
* Document empty meta in Sensitive Data Scanner responses [#2308](https://github.com/DataDog/datadog-api-client-rust/pull/2308)
* Move CSM Ownership endpoints to /api/v2/security/ownership [#2307](https://github.com/DataDog/datadog-api-client-rust/pull/2307)
* Rename Case Management notebook models [#2286](https://github.com/DataDog/datadog-api-client-rust/pull/2286)
* Default logs archive compression to ZSTD [#2266](https://github.com/DataDog/datadog-api-client-rust/pull/2266)
* Correct parameter limits and metric types for Get a list of metrics [#2258](https://github.com/DataDog/datadog-api-client-rust/pull/2258)
* Add traces pipeline type to Observability Pipelines [#2244](https://github.com/DataDog/datadog-api-client-rust/pull/2244)
* Rename DORA Metrics API section to Delivery Performance [#2202](https://github.com/DataDog/datadog-api-client-rust/pull/2202)

### Deprecated
* Deprecate legacy Workload Protection agent rule read endpoints [#2511](https://github.com/DataDog/datadog-api-client-rust/pull/2511)
* Deprecate np_rule_id on work item views [#2456](https://github.com/DataDog/datadog-api-client-rust/pull/2456)
* Deprecate v1 key management endpoints [#2444](https://github.com/DataDog/datadog-api-client-rust/pull/2444)
* Deprecate `service` in data-streams Topology Map widgets [#2413](https://github.com/DataDog/datadog-api-client-rust/pull/2413)
* Move metric bulk-tags endpoints sunset date to 2026-11-01 [#2313](https://github.com/DataDog/datadog-api-client-rust/pull/2313)
* Deprecate V1 Post an event and drop the V2 category caveat [#2262](https://github.com/DataDog/datadog-api-client-rust/pull/2262)
* Add deprecation notice for estimated usage types in Usage Metering API endpoints [#2247](https://github.com/DataDog/datadog-api-client-rust/pull/2247)

### Removed
* Remove key and description from Feature Flags environment responses [#2448](https://github.com/DataDog/datadog-api-client-rust/pull/2448)
* Make legacy Workload Protection agent rule write operations private [#2407](https://github.com/DataDog/datadog-api-client-rust/pull/2407)
* Remove deprecated control_id from GovernanceControlDetectionAttributes [#2382](https://github.com/DataDog/datadog-api-client-rust/pull/2382)
* Make legacy Workload Protection policy download private [#2361](https://github.com/DataDog/datadog-api-client-rust/pull/2361)
* Remove deprecated metric bulk-tags endpoints from public docs and SDKs [#2321](https://github.com/DataDog/datadog-api-client-rust/pull/2321)
* Convert the legacy SPA endpoints to private operations [#2227](https://github.com/DataDog/datadog-api-client-rust/pull/2227)
* Mark Network Health Insights API as private [#2183](https://github.com/DataDog/datadog-api-client-rust/pull/2183)
* Remove Salesforce Incidents API spec, tests, and private endpoints [#2084](https://github.com/DataDog/datadog-api-client-rust/pull/2084)

## 0.38.0/2026-10-13

### Added
* Clarify JavaScript source map listing and pagination [#2198](https://github.com/DataDog/datadog-api-client-rust/pull/2198)
* Document public Deployment Gate and rule evaluation endpoints [#2197](https://github.com/DataDog/datadog-api-client-rust/pull/2197)
* Add Heatgrid dashboard widget support [#2194](https://github.com/DataDog/datadog-api-client-rust/pull/2194)
* Mark Bits Investigation endpoints as stable [#2193](https://github.com/DataDog/datadog-api-client-rust/pull/2193)
* Add endpoint to override the severity of security findings [#2190](https://github.com/DataDog/datadog-api-client-rust/pull/2190)
* Add reroute_to_team action to On-Call team routing rules [#2189](https://github.com/DataDog/datadog-api-client-rust/pull/2189)
* Include the matched shard in the SPA v2 response [#2188](https://github.com/DataDog/datadog-api-client-rust/pull/2188)
* Add aggregate event-time configuration to Observability Pipelines [#2182](https://github.com/DataDog/datadog-api-client-rust/pull/2182)
* Publish Cloud Cost Management cloud account listing [#2181](https://github.com/DataDog/datadog-api-client-rust/pull/2181)
* Add AI Impact user activity endpoint [#2173](https://github.com/DataDog/datadog-api-client-rust/pull/2173)
* Rename Patch a deployment event to Mark a deployment as failed by ID [#2172](https://github.com/DataDog/datadog-api-client-rust/pull/2172)
* Promote Mark a deployment as failed by version endpoint to GA [#2171](https://github.com/DataDog/datadog-api-client-rust/pull/2171)
* Document Supply Chain Firewall reports API [#2170](https://github.com/DataDog/datadog-api-client-rust/pull/2170)
* Add compatibleVersion to security monitoring rule responses [#2167](https://github.com/DataDog/datadog-api-client-rust/pull/2167)
* Add CI job logs intake API [#2165](https://github.com/DataDog/datadog-api-client-rust/pull/2165)
* Add Archive Search endpoints to the public API [#2163](https://github.com/DataDog/datadog-api-client-rust/pull/2163)
* Add SPA recommendations v2 endpoint [#2162](https://github.com/DataDog/datadog-api-client-rust/pull/2162)
* Add dashboard experience type to API responses [#2161](https://github.com/DataDog/datadog-api-client-rust/pull/2161)
* Extend Cloud Auth Config endpoints to support new GitHub provider [#2160](https://github.com/DataDog/datadog-api-client-rust/pull/2160)
* Add case_stream to dashboard list stream sources [#2155](https://github.com/DataDog/datadog-api-client-rust/pull/2155)
* Add metrics enrichment table processor to Observability Pipelines [#2154](https://github.com/DataDog/datadog-api-client-rust/pull/2154)
* Add bits_ai_auto_investigate to synthetics test options [#2151](https://github.com/DataDog/datadog-api-client-rust/pull/2151)
* Document `source` field in DataDeletionResponseItemAttributes [#2150](https://github.com/DataDog/datadog-api-client-rust/pull/2150)
* Document Flink as a Confluent Cloud resource type [#2146](https://github.com/DataDog/datadog-api-client-rust/pull/2146)
* Document recently updated entities endpoint and entity_type parameter [#2145](https://github.com/DataDog/datadog-api-client-rust/pull/2145)
* Publish stable Experiments v2 APIs [#2142](https://github.com/DataDog/datadog-api-client-rust/pull/2142)
* Document leak information on personal and service access tokens [#2138](https://github.com/DataDog/datadog-api-client-rust/pull/2138)
* Increase Reference Tables Upsert/DeleteRows payload limit to 1 MiB [#2127](https://github.com/DataDog/datadog-api-client-rust/pull/2127)
* add recipient_email and servicenow to team notification rule [#2124](https://github.com/DataDog/datadog-api-client-rust/pull/2124)
* Document the meta object returned by Reference Tables Get rows by id [#2108](https://github.com/DataDog/datadog-api-client-rust/pull/2108)
* Add support for general investigations to Bits Investigations trigger API [#2101](https://github.com/DataDog/datadog-api-client-rust/pull/2101)
* Document managed prompt message placeholders [#2075](https://github.com/DataDog/datadog-api-client-rust/pull/2075)

### Changed
* Document AI Impact user activity endpoint under DORA Metrics [#2192](https://github.com/DataDog/datadog-api-client-rust/pull/2192)
* Document dashboard quality scores in usage APIs [#2179](https://github.com/DataDog/datadog-api-client-rust/pull/2179)
* Update signalsDetected description to reflect risk-contributing signals [#2095](https://github.com/DataDog/datadog-api-client-rust/pull/2095)

### Fixed
* Allow null default_value in governance control parameter definitions [#2191](https://github.com/DataDog/datadog-api-client-rust/pull/2191)
* Remove bearer token auth from the CreateEvent intake endpoint [#2187](https://github.com/DataDog/datadog-api-client-rust/pull/2187)
* Clarify the Archive Search tag description [#2174](https://github.com/DataDog/datadog-api-client-rust/pull/2174)
* Fix Workload Protection policy creation success response to 201 Created [#2166](https://github.com/DataDog/datadog-api-client-rust/pull/2166)
* Document DDSQL query permissions and OAuth scope [#2144](https://github.com/DataDog/datadog-api-client-rust/pull/2144)
* Specify UUID format for Databricks Private Action Runner connection fields [#2129](https://github.com/DataDog/datadog-api-client-rust/pull/2129)
* CCM Recommendations API - Re-add filter request attribute and fix sort examples [#2114](https://github.com/DataDog/datadog-api-client-rust/pull/2114)
* Automation pipelines require ID in updates and use different request/response schemas [#2043](https://github.com/DataDog/datadog-api-client-rust/pull/2043)
* RUM Rename feature to journey strong link to link in comments and desc [#2014](https://github.com/DataDog/datadog-api-client-rust/pull/2014)
* Document missing limitations and 409 response for org disable endpoint [#1860](https://github.com/DataDog/datadog-api-client-rust/pull/1860)

### Deprecated
* Deprecate Salesforce Incidents API endpoints [#2184](https://github.com/DataDog/datadog-api-client-rust/pull/2184)

### Removed
* Retire the RUM aggregated signals and problems endpoint [#2147](https://github.com/DataDog/datadog-api-client-rust/pull/2147)

## 0.37.0/2026-09-24

### Added
* Add bearer auth to endpoints that support api app key auth [#2117](https://github.com/DataDog/datadog-api-client-rust/pull/2117)
* Document Deployment Gate evaluation APIs [#2116](https://github.com/DataDog/datadog-api-client-rust/pull/2116)
* Update GCP V2 API spec to support is_org_folder_resource_collection_enabled  [#2110](https://github.com/DataDog/datadog-api-client-rust/pull/2110)
* allow billing read for ListQuotas GET endpoint [#2102](https://github.com/DataDog/datadog-api-client-rust/pull/2102)
* Document run_as attribute and with_run_as param for downtime v2 API [#2096](https://github.com/DataDog/datadog-api-client-rust/pull/2096)
* Add draft monitor permissions definition [#2090](https://github.com/DataDog/datadog-api-client-rust/pull/2090)
* Add sensitivePrivileges field to Workflow Automation spec [#2089](https://github.com/DataDog/datadog-api-client-rust/pull/2089)
* Document GetBudget response metadata [#2079](https://github.com/DataDog/datadog-api-client-rust/pull/2079)
* LLMObs Document version-pinned prompt composition [#2074](https://github.com/DataDog/datadog-api-client-rust/pull/2074)
* Add versioned prompt configuration [#2073](https://github.com/DataDog/datadog-api-client-rust/pull/2073)
* Document OAuth v2 OIDC discovery endpoint [#2072](https://github.com/DataDog/datadog-api-client-rust/pull/2072)
* Add prometheus remote write source and sink to obs-pipelines public api spec [#2066](https://github.com/DataDog/datadog-api-client-rust/pull/2066)
* Allow up to three timeseries anomaly investigation results [#2065](https://github.com/DataDog/datadog-api-client-rust/pull/2065)
* Security findings default and regular inbox rules API spec [#2063](https://github.com/DataDog/datadog-api-client-rust/pull/2063)
* Add Integration Accounts v2 API for Snowflake [#2062](https://github.com/DataDog/datadog-api-client-rust/pull/2062)
* Add downtime duration policy to Monitor Config Policy API spec [#2060](https://github.com/DataDog/datadog-api-client-rust/pull/2060)
* Add overflow and metrics destinations, deprecate generate_datadog_metrics, add custom auth for http_client [#2059](https://github.com/DataDog/datadog-api-client-rust/pull/2059)
* promote GET `/api/v2/on-call/schedules` to a public ListOnCallSchedules operation [#2058](https://github.com/DataDog/datadog-api-client-rust/pull/2058)
* Add documentation for name filter query parameter in ListStatusPages [#2056](https://github.com/DataDog/datadog-api-client-rust/pull/2056)
* Add embedded app widgets to the Dashboard API [#2051](https://github.com/DataDog/datadog-api-client-rust/pull/2051)
* Support frontend annotation display blocks [#2050](https://github.com/DataDog/datadog-api-client-rust/pull/2050)
* Accept the linear ticket creation target in security pipelines automation [#2049](https://github.com/DataDog/datadog-api-client-rust/pull/2049)
* Add timeseries anomaly investigations API [#2040](https://github.com/DataDog/datadog-api-client-rust/pull/2040)
* Add monitor IDs to deployment rules [#2038](https://github.com/DataDog/datadog-api-client-rust/pull/2038)
* Change usage quotas public APIs to only required billing_edit [#2037](https://github.com/DataDog/datadog-api-client-rust/pull/2037)
* Add `sensitive_data` and `serverless_function_code_vulnerability` to security finding notification API spec [#2036](https://github.com/DataDog/datadog-api-client-rust/pull/2036)
* Add Integration Accounts v2 API for Databricks [#2032](https://github.com/DataDog/datadog-api-client-rust/pull/2032)
* Add source to target and model configuration options to data quality monitors [#2029](https://github.com/DataDog/datadog-api-client-rust/pull/2029)
* Publish product catalog SKUs and pricing API in preview [#2028](https://github.com/DataDog/datadog-api-client-rust/pull/2028)
* Add unit cost ROI endpoints to Cloud Cost Management [#2027](https://github.com/DataDog/datadog-api-client-rust/pull/2027)
* Update Observability Pipelines Splunk TCP source in OpenAPI spec [#2026](https://github.com/DataDog/datadog-api-client-rust/pull/2026)
* Add annotated interaction details endpoint [#2020](https://github.com/DataDog/datadog-api-client-rust/pull/2020)
* [DEM-68] - Publish DEM Journey APIs [#2018](https://github.com/DataDog/datadog-api-client-rust/pull/2018)
* Add canceled_description to maintenance response attributes [#2016](https://github.com/DataDog/datadog-api-client-rust/pull/2016)
* Add Feature Flag creation options [#2010](https://github.com/DataDog/datadog-api-client-rust/pull/2010)
* Add workflow run as configuration [#1993](https://github.com/DataDog/datadog-api-client-rust/pull/1993)
* Document NDM device tag sources [#1976](https://github.com/DataDog/datadog-api-client-rust/pull/1976)
* Promote Code Coverage v2 endpoints to stable [#1946](https://github.com/DataDog/datadog-api-client-rust/pull/1946)
* Document include_scopes query param on GET /api/v2/permissions [#1908](https://github.com/DataDog/datadog-api-client-rust/pull/1908)

### Removed
* Remove deprecated queried_tags_window_seconds and related_asset_tags fields [#2113](https://github.com/DataDog/datadog-api-client-rust/pull/2113)
* Deprecate POST incidents /cases/page endpoint [#2103](https://github.com/DataDog/datadog-api-client-rust/pull/2103)
* Remove actor_handle and actor_type from the CSM ownership feedback request [#2033](https://github.com/DataDog/datadog-api-client-rust/pull/2033)

### Fixed
* Fix static analysis OpenAPI drift [#2112](https://github.com/DataDog/datadog-api-client-rust/pull/2112)
* Allow SDS configuration metadata extensions [#2109](https://github.com/DataDog/datadog-api-client-rust/pull/2109)
* Fix cost recommendations JSON API request schema [#2097](https://github.com/DataDog/datadog-api-client-rust/pull/2097)
* Add Private Action Runner flag to API key schemas [#2094](https://github.com/DataDog/datadog-api-client-rust/pull/2094)
* Document monitor scope for investigations [#2068](https://github.com/DataDog/datadog-api-client-rust/pull/2068)
* Fix static-analysis-api spec drift [#2053](https://github.com/DataDog/datadog-api-client-rust/pull/2053)

### Changed
* Normalize Twilio and Elastic Cloud integration account specs [#2087](https://github.com/DataDog/datadog-api-client-rust/pull/2087)
* Use JSONAPI error schema for cost tag endpoints [#2083](https://github.com/DataDog/datadog-api-client-rust/pull/2083)
* Fix GetBudget costs_unit.id type to integer [#2081](https://github.com/DataDog/datadog-api-client-rust/pull/2081)
* Add role policy type to org group policies [#2030](https://github.com/DataDog/datadog-api-client-rust/pull/2030)

### Deprecated
* Deprecate OCI config listing endpoint [#2011](https://github.com/DataDog/datadog-api-client-rust/pull/2011)

## 0.36.0/2026-09-02

### Added
* Add opentelemetry metrics destination to observability pipelines public api spec [#2002](https://github.com/DataDog/datadog-api-client-rust/pull/2002)
* Add incident and Slack reaction triggers to Workflow Automation [#2001](https://github.com/DataDog/datadog-api-client-rust/pull/2001)
* Publish unstable STIX ingestion API [#2000](https://github.com/DataDog/datadog-api-client-rust/pull/2000)
* [AGV-1598] Add is_iac support to send X-Datadog-Managed-By header [#1991](https://github.com/DataDog/datadog-api-client-rust/pull/1991)
* Add warmup, fail_on_no_groups_found, and fail_on_no_data to Deployment Gates monitor rule options [#1990](https://github.com/DataDog/datadog-api-client-rust/pull/1990)
* Add server.response.body.raw WAF address [#1977](https://github.com/DataDog/datadog-api-client-rust/pull/1977)
* Fix estimate endpoint query params to match live schema [#1971](https://github.com/DataDog/datadog-api-client-rust/pull/1971)
* Add OpenAPI docs for usage quotas admin [#1970](https://github.com/DataDog/datadog-api-client-rust/pull/1970)
* Add zstd/compression to archive destinations [#1968](https://github.com/DataDog/datadog-api-client-rust/pull/1968)
* Sync LLM Obs annotation access docs [#1962](https://github.com/DataDog/datadog-api-client-rust/pull/1962)
* RUM - Make exclusion filter operations public [#1960](https://github.com/DataDog/datadog-api-client-rust/pull/1960)
* API spec for severity modifiers automation pipelines [#1951](https://github.com/DataDog/datadog-api-client-rust/pull/1951)
* Add bundle_config to Monitor Notification Rule [#1950](https://github.com/DataDog/datadog-api-client-rust/pull/1950)
* Document RUM retention quota config API [#1949](https://github.com/DataDog/datadog-api-client-rust/pull/1949)
* Add Integration Accounts v2 API for Twilio and Elastic Cloud [#1945](https://github.com/DataDog/datadog-api-client-rust/pull/1945)
* Add endpoint_target field to Splunk HEC destination [#1944](https://github.com/DataDog/datadog-api-client-rust/pull/1944)
* Add public Execution Policies endpoints [#1940](https://github.com/DataDog/datadog-api-client-rust/pull/1940)
* Add OpenAPI spec for RUM Teams Ownership public API [#1935](https://github.com/DataDog/datadog-api-client-rust/pull/1935)
* Add tags to Action Connection API spec [#1934](https://github.com/DataDog/datadog-api-client-rust/pull/1934)
* Add Work Management note to Case Management API tag description [#1932](https://github.com/DataDog/datadog-api-client-rust/pull/1932)
* Add OAuth support for v2 Logs queries [#1931](https://github.com/DataDog/datadog-api-client-rust/pull/1931)
* Declare OAuth support for Events Search [#1929](https://github.com/DataDog/datadog-api-client-rust/pull/1929)
* Add is_deleted query parameter to ListSLOs [#1899](https://github.com/DataDog/datadog-api-client-rust/pull/1899)

### Changed
* Promote usage quotas admin endpoints to public unstable [#1996](https://github.com/DataDog/datadog-api-client-rust/pull/1996)
* AI Gateway - Fully type private beta control plane API [#1986](https://github.com/DataDog/datadog-api-client-rust/pull/1986)
* Fix SCA OpenAPI drift [#1982](https://github.com/DataDog/datadog-api-client-rust/pull/1982)
* Mark Data Deletion API as GA and update documentation [#1966](https://github.com/DataDog/datadog-api-client-rust/pull/1966)
* Update CODEOWNERS to IDP pack [#1948](https://github.com/DataDog/datadog-api-client-rust/pull/1948)
* Remove status_pages_settings_write as an accepted permission from Status Pages publishing APIs [#1942](https://github.com/DataDog/datadog-api-client-rust/pull/1942)
* Rename Tag Policies to Tag Rules and move to /api/v2/governance/tag_rules [#1914](https://github.com/DataDog/datadog-api-client-rust/pull/1914)

### Fixed
* Fix CreateTeamConnections example missing required type fields [#1985](https://github.com/DataDog/datadog-api-client-rust/pull/1985)
* Fix ARM API security spec drift [#1975](https://github.com/DataDog/datadog-api-client-rust/pull/1975)

### Removed
* Rename spec to RUM Retention Quotas and remove unsupported mode [#1969](https://github.com/DataDog/datadog-api-client-rust/pull/1969)
* Make LLM Observability data deletion endpoint private [#1939](https://github.com/DataDog/datadog-api-client-rust/pull/1939)

### Deprecated
* Mark unused AWS logs v1 endpoints as deprecated [#1770](https://github.com/DataDog/datadog-api-client-rust/pull/1770)

## 0.35.0/2026-08-12

### Changed
* 200 col lim explicit in api docs [#1928](https://github.com/DataDog/datadog-api-client-rust/pull/1928)
* Add GET/PATCH /api/v2/ci/github/accounts to CI Visibility spec [#1916](https://github.com/DataDog/datadog-api-client-rust/pull/1916)
* Mark supported_values as nullable and remove unused detection_frequency in Governance Console API [#1912](https://github.com/DataDog/datadog-api-client-rust/pull/1912)

### Added
* Add llm-observability alert monitor type [#1927](https://github.com/DataDog/datadog-api-client-rust/pull/1927)
* Add allowed_resources to Deployment Gates FDD rule options [#1926](https://github.com/DataDog/datadog-api-client-rust/pull/1926)
* Document meta.idempotency_key in CreateDegradation and UpdateDegradation [#1920](https://github.com/DataDog/datadog-api-client-rust/pull/1920)
*  Add spec for maintenance update edit endpoint [#1909](https://github.com/DataDog/datadog-api-client-rust/pull/1909)
* Document PATCH /api/v2/dora/deployments [#1905](https://github.com/DataDog/datadog-api-client-rust/pull/1905)

### Removed
* Update Status Pages UpdateStatusPage documentation to reflect enabled attribute deprecation [#1924](https://github.com/DataDog/datadog-api-client-rust/pull/1924)
* Make RUM rate limit config API private pending rename [#1918](https://github.com/DataDog/datadog-api-client-rust/pull/1918)

### Fixed
* Remove redundant otel fields from Fleet Automation v2 agent detail endpoint [#1915](https://github.com/DataDog/datadog-api-client-rust/pull/1915)

## 0.34.0/2026-08-06

### Fixed
* Fleet Automation v2 remove deprecated or redundant agent detail fields [#1903](https://github.com/DataDog/datadog-api-client-rust/pull/1903)
* Uppercase automation rule trigger and action type enum values [#1896](https://github.com/DataDog/datadog-api-client-rust/pull/1896)
* Fix broken JSON API shape for security monitoring rules bulk delete [#1870](https://github.com/DataDog/datadog-api-client-rust/pull/1870)
* Document CNM API authorization requirements [#1867](https://github.com/DataDog/datadog-api-client-rust/pull/1867)
* Fix incident user-defined role policy not required on create [#1855](https://github.com/DataDog/datadog-api-client-rust/pull/1855)
* Document 409 and 412 error codes for UpsertRows/DeleteRows [#1839](https://github.com/DataDog/datadog-api-client-rust/pull/1839)
* Add `template_variables` to Notebooks v1 API spec [#1811](https://github.com/DataDog/datadog-api-client-rust/pull/1811)

### Added
* data quality monitor sensitivity definition [#1898](https://github.com/DataDog/datadog-api-client-rust/pull/1898)
* Add SSE-KMS encryption fields to ObservabilityPipelineAmazonS3Destination for datadog_archives [#1887](https://github.com/DataDog/datadog-api-client-rust/pull/1887)
* Adds documentation for historical metrics endpoints [#1885](https://github.com/DataDog/datadog-api-client-rust/pull/1885)
* Promote RUM Operations endpoints from private to public [#1882](https://github.com/DataDog/datadog-api-client-rust/pull/1882)
* Remove unit conversion notes from usage metering descriptions [#1879](https://github.com/DataDog/datadog-api-client-rust/pull/1879)
* Add impact_score and impact_level to Flaky Test Management API spec [#1874](https://github.com/DataDog/datadog-api-client-rust/pull/1874)
* Add list custom LLM Obs evaluator configs endpoint [#1872](https://github.com/DataDog/datadog-api-client-rust/pull/1872)
* Add TLS support and server_name SNI option to Observability Pipelines client components [#1866](https://github.com/DataDog/datadog-api-client-rust/pull/1866)
* Add workflow schedule overlap behavior [#1865](https://github.com/DataDog/datadog-api-client-rust/pull/1865)
* Add notice templates to the Status Pages API spec [#1864](https://github.com/DataDog/datadog-api-client-rust/pull/1864)
* Add `key-value` type in Logs Array processor [#1863](https://github.com/DataDog/datadog-api-client-rust/pull/1863)
* Expand incidents postmortem-templates spec to full CRUD contract [#1857](https://github.com/DataDog/datadog-api-client-rust/pull/1857)
* Remove unstable tags from Case Management APIs [#1856](https://github.com/DataDog/datadog-api-client-rust/pull/1856)
* Add CSM Ownership settings endpoints [#1853](https://github.com/DataDog/datadog-api-client-rust/pull/1853)
* Add DD_ENV filter to Feature Flags environments API [#1852](https://github.com/DataDog/datadog-api-client-rust/pull/1852)
* Add feature-flag type to restriction policies [#1847](https://github.com/DataDog/datadog-api-client-rust/pull/1847)
* Add Exclude-mode tag usage fields to tag indexing rules [#1846](https://github.com/DataDog/datadog-api-client-rust/pull/1846)
* Add public API spec for LLM Observability prompt registry CRUD endpoints [#1845](https://github.com/DataDog/datadog-api-client-rust/pull/1845)
* Add public DDSQL tabular query endpoints [#1844](https://github.com/DataDog/datadog-api-client-rust/pull/1844)
* Add function and cloud_function fields to Azure and GCP scan options [#1842](https://github.com/DataDog/datadog-api-client-rust/pull/1842)
* Add WAF custom rule file addresses [#1841](https://github.com/DataDog/datadog-api-client-rust/pull/1841)
* Make incident user-defined-roles API public but keep it unstable [#1838](https://github.com/DataDog/datadog-api-client-rust/pull/1838)
* Add OpenAPI spec for GET /api/v2/org_group_policy_suggestions [#1837](https://github.com/DataDog/datadog-api-client-rust/pull/1837)
* Add cloud-agnostic account filters endpoints to Cloud Cost Management [#1836](https://github.com/DataDog/datadog-api-client-rust/pull/1836)
* Add GET endpoint for custom forecast [#1832](https://github.com/DataDog/datadog-api-client-rust/pull/1832)
* Add OpenAPI specs for ListDatasetReportSchedules and PrintReport [#1830](https://github.com/DataDog/datadog-api-client-rust/pull/1830)
* Add editable field to critical assets attributes [#1829](https://github.com/DataDog/datadog-api-client-rust/pull/1829)
* Add GET /api/v2/on-call/schedules/schedule_id/responders spec [#1827](https://github.com/DataDog/datadog-api-client-rust/pull/1827)
* Add OpenAPI spec for hostmap widgwet DDSQL request shape, deprecate legacy metric shape [#1819](https://github.com/DataDog/datadog-api-client-rust/pull/1819)
* Document secmon-public-api Entra ID integration endpoints [#1817](https://github.com/DataDog/datadog-api-client-rust/pull/1817)
* Add AWS integration metric name filters and preview endpoints [#1815](https://github.com/DataDog/datadog-api-client-rust/pull/1815)
* Add public unstable spec for Security Findings Linear endpoints [#1810](https://github.com/DataDog/datadog-api-client-rust/pull/1810)
* Add workload activity rule type to notification rules [#1808](https://github.com/DataDog/datadog-api-client-rust/pull/1808)
* Add configuration attribute to incident type schema [#1807](https://github.com/DataDog/datadog-api-client-rust/pull/1807)
* Add OpenAPI spec for POST /api/v2/snapshot [#1806](https://github.com/DataDog/datadog-api-client-rust/pull/1806)
* Add SSE-KMS encryption fields to ObservabilityPipelineAmazonS3GenericDestination [#1805](https://github.com/DataDog/datadog-api-client-rust/pull/1805)
* Add included rows to batchrowsquery and pagination meta to listrows for reference tables responses [#1802](https://github.com/DataDog/datadog-api-client-rust/pull/1802)
* security-monitoring - add description field to critical assets API spec [#1801](https://github.com/DataDog/datadog-api-client-rust/pull/1801)
* Mark ServiceNow triage endpoints as stable [#1799](https://github.com/DataDog/datadog-api-client-rust/pull/1799)
* Add OpenAPI spec `version` attribute for Logs Transactions V2 Preview [#1797](https://github.com/DataDog/datadog-api-client-rust/pull/1797)
* Page related updates to synthetics  [#1796](https://github.com/DataDog/datadog-api-client-rust/pull/1796)
* Add Obs Pipeline Grok processor updates to OpenAPI Spec [#1794](https://github.com/DataDog/datadog-api-client-rust/pull/1794)
* Add public v2 OpenAPI operations for governance console [#1787](https://github.com/DataDog/datadog-api-client-rust/pull/1787)
* Add UK1 [#1782](https://github.com/DataDog/datadog-api-client-rust/pull/1782)
* Add OpenAPI spec for identity providers and Authorized client apis [#1745](https://github.com/DataDog/datadog-api-client-rust/pull/1745)
* Add DashboardDefaultTimeframe schema and default_timeframe to Dashboard [#1703](https://github.com/DataDog/datadog-api-client-rust/pull/1703)
* Add OpenAPI spec for api v2 rum config [#1701](https://github.com/DataDog/datadog-api-client-rust/pull/1701)
* Add OpenAPI specifications for incidents-rapid-api endpoints [#1677](https://github.com/DataDog/datadog-api-client-rust/pull/1677)

### Changed
* Fleet Automation promote ready v2 endpoints to public [#1891](https://github.com/DataDog/datadog-api-client-rust/pull/1891)
* Migrate tag-policies routes to snake_case [#1873](https://github.com/DataDog/datadog-api-client-rust/pull/1873)
* Deprecate report-related endpoints from SLO documentation [#1871](https://github.com/DataDog/datadog-api-client-rust/pull/1871)
* Update documentation according to new content pack states endpoint response shape [#1854](https://github.com/DataDog/datadog-api-client-rust/pull/1854)
* Mark Linear security findings endpoints as stable [#1849](https://github.com/DataDog/datadog-api-client-rust/pull/1849)
* Mark custom forecast endpoints as generally available [#1848](https://github.com/DataDog/datadog-api-client-rust/pull/1848)
* Change TopologyMapWidgetDefinition to oneOf with TopologyMapServiceMapDefinitionServiceMap [#1820](https://github.com/DataDog/datadog-api-client-rust/pull/1820)
* Update ListAssetsSBOMs spec - require asset_type on first page, add ServerlessFunction asset type [#1813](https://github.com/DataDog/datadog-api-client-rust/pull/1813)
* Fix DORA deployment and incident read responses to use date-time timestamps [#1812](https://github.com/DataDog/datadog-api-client-rust/pull/1812)
* Allow using access key to specify AWS s3 integration in create / update logs archives [#1753](https://github.com/DataDog/datadog-api-client-rust/pull/1753)
* Add saved filters endpoints to the Feature Flags API [#1732](https://github.com/DataDog/datadog-api-client-rust/pull/1732)

### Removed
* Remove prerequisite, table_id, and attached_to fields from incident user-defined field API [#1816](https://github.com/DataDog/datadog-api-client-rust/pull/1816)

## 0.33.0/2026-06-30

### Added
* Add the uk1 data center. [#1795](https://github.com/DataDog/datadog-api-client-rust/pull/1795)
* [obs-pipelines] Add TLS support to cloud_prem destination [#1789](https://github.com/DataDog/datadog-api-client-rust/pull/1789)
* Add OpenAPI spec for k9-integration-api security findings and vulnerabilities [#1786](https://github.com/DataDog/datadog-api-client-rust/pull/1786)
* Document metrics volume includes [#1784](https://github.com/DataDog/datadog-api-client-rust/pull/1784)
* Add buffer configuration to ClickHouse destination [#1783](https://github.com/DataDog/datadog-api-client-rust/pull/1783)
* Add public API endpoints for feature flag variant create, update, and delete [#1781](https://github.com/DataDog/datadog-api-client-rust/pull/1781)
* Add public v2 OpenAPI operations for governance controls [#1779](https://github.com/DataDog/datadog-api-client-rust/pull/1779)
* Add ObservabilityPipelineClickhouseDestination to OpenAPI spec [#1778](https://github.com/DataDog/datadog-api-client-rust/pull/1778)
* Add ObservabilityPipelineWebsocketSource to schema [#1776](https://github.com/DataDog/datadog-api-client-rust/pull/1776)
* Add security_filters and rules resource types to terraform export endpoints [#1774](https://github.com/DataDog/datadog-api-client-rust/pull/1774)
* Add OpenAPI for Cloud Cost Management custom forecast endpoints [#1773](https://github.com/DataDog/datadog-api-client-rust/pull/1773)
* Add Edit and Delete Notice Update and Slack icon support in API spec [#1769](https://github.com/DataDog/datadog-api-client-rust/pull/1769)
* Add OpenAPI spec for RUM Remote Config endpoints [#1766](https://github.com/DataDog/datadog-api-client-rust/pull/1766)
* Add OpenAPI spec for code-coverage PR summary and files endpoints [#1765](https://github.com/DataDog/datadog-api-client-rust/pull/1765)
* Add public API for security findings automation rules [#1762](https://github.com/DataDog/datadog-api-client-rust/pull/1762)
* Add OpenAPI spec for governance insights [#1757](https://github.com/DataDog/datadog-api-client-rust/pull/1757)
* Add OpenAPI specs for reporting schedule endpoints [#1751](https://github.com/DataDog/datadog-api-client-rust/pull/1751)
* Add LogsArrayMapProcessor to OpenAPI v1 spec [#1723](https://github.com/DataDog/datadog-api-client-rust/pull/1723)
* Update GetBudget API spec with cost query parameters and custom forecast fields [#1722](https://github.com/DataDog/datadog-api-client-rust/pull/1722)

### Changed
* Update worked_by param to accept handle instead of UUID [#1793](https://github.com/DataDog/datadog-api-client-rust/pull/1793)
* Add support for running CI jobs [#1780](https://github.com/DataDog/datadog-api-client-rust/pull/1780)
* feat(test-optimization): update service settings API with override and inherit fields [#1764](https://github.com/DataDog/datadog-api-client-rust/pull/1764)
* Mark tag indexing rule endpoints as Preview in API spec [#1763](https://github.com/DataDog/datadog-api-client-rust/pull/1763)

### Deprecated
* Remove Compliance Findings rule-based view endpoint from OpenAPI v2 [#1790](https://github.com/DataDog/datadog-api-client-rust/pull/1790)

### Fixed
* Fix test by adding on_missing_data options to the req payload [#1788](https://github.com/DataDog/datadog-api-client-rust/pull/1788)

## 0.32.0/2026-06-17

### Added
* Add captureNetworkPayloads for Synthetics Browser tests [#1761](https://github.com/DataDog/datadog-api-client-rust/pull/1761)
* Set x-keep-typed-in-additional-properties on UsageSummary schemas [#1760](https://github.com/DataDog/datadog-api-client-rust/pull/1760)
* add OpenAPI spec for Tag Policies API [#1756](https://github.com/DataDog/datadog-api-client-rust/pull/1756)
* Mark ServiceNow triage endpoints as stable [#1754](https://github.com/DataDog/datadog-api-client-rust/pull/1754)
* Add restore rule version endpoint in detection rules [#1746](https://github.com/DataDog/datadog-api-client-rust/pull/1746)
* Document LLM Observability Patterns API [#1744](https://github.com/DataDog/datadog-api-client-rust/pull/1744)
* Add OpenAPI spec for max session duration endpoint [#1741](https://github.com/DataDog/datadog-api-client-rust/pull/1741)
* Additional Forms v2 API endpoints [#1740](https://github.com/DataDog/datadog-api-client-rust/pull/1740)
* Add observability pipelines Generate metrics processor [#1737](https://github.com/DataDog/datadog-api-client-rust/pull/1737)
* Add GET /api/v2/integration/slack/user-bindings to Slack integration spec [#1735](https://github.com/DataDog/datadog-api-client-rust/pull/1735)
* Add OpenAPI spec for CSM settings endpoints [#1734](https://github.com/DataDog/datadog-api-client-rust/pull/1734)
* Add OpenAPI spec for CSM ownership-api endpoints [#1733](https://github.com/DataDog/datadog-api-client-rust/pull/1733)
* Add configuration field to deployment gates evaluation API [#1729](https://github.com/DataDog/datadog-api-client-rust/pull/1729)
* Add triage endpoint and fields to IoC Explorer API docs [#1728](https://github.com/DataDog/datadog-api-client-rust/pull/1728)
* Add GetSingleEntityContext endpoint to security monitoring spec [#1726](https://github.com/DataDog/datadog-api-client-rust/pull/1726)
* Add int64 format and extract inline schemas [#1725](https://github.com/DataDog/datadog-api-client-rust/pull/1725)
* Add metric filter query parameter to Cloud Cost Management tag metadata tag sources endpoint [#1724](https://github.com/DataDog/datadog-api-client-rust/pull/1724)
* Document SendSecurityMonitoringNotificationPreview endpoint [#1721](https://github.com/DataDog/datadog-api-client-rust/pull/1721)
* Add filter[owned_by] parameter to GET /api/v2/application_keys [#1720](https://github.com/DataDog/datadog-api-client-rust/pull/1720)
* Add OpenAPI spec for App Builder Forms v2 API  [#1718](https://github.com/DataDog/datadog-api-client-rust/pull/1718)
* Add JWT authentication type for Synthetics HTTP API tests [#1717](https://github.com/DataDog/datadog-api-client-rust/pull/1717)
* Add shared dashboard list OpenAPI spec [#1714](https://github.com/DataDog/datadog-api-client-rust/pull/1714)
* Expose usage summary keys for June SKUs [#1713](https://github.com/DataDog/datadog-api-client-rust/pull/1713)
* Add OpenAPI spec for SAML configuration endpoints [#1712](https://github.com/DataDog/datadog-api-client-rust/pull/1712)
* Add slo_query to SLO Correction API for global correction support [#1711](https://github.com/DataDog/datadog-api-client-rust/pull/1711)
* Add OpenAPI spec for /api/v2/network-health-insights [#1709](https://github.com/DataDog/datadog-api-client-rust/pull/1709)
* [error-tracking] Add Linear issue to API endpoints response schemas [#1708](https://github.com/DataDog/datadog-api-client-rust/pull/1708)
* Add OpenAPI spec for ASM services v2 endpoint [#1707](https://github.com/DataDog/datadog-api-client-rust/pull/1707)
* Add OpenAPI specs for SCA licenses and dependency scan endpoints [#1706](https://github.com/DataDog/datadog-api-client-rust/pull/1706)
* Add OpenAPI spec for stegadography get-widgets endpoint [#1702](https://github.com/DataDog/datadog-api-client-rust/pull/1702)
* Add OpenAPI spec for OAuth2 well-known sites endpoint [#1700](https://github.com/DataDog/datadog-api-client-rust/pull/1700)
* Add available_fields endpoint to usage summary [#1699](https://github.com/DataDog/datadog-api-client-rust/pull/1699)
* add issue_stream to public spec  [#1697](https://github.com/DataDog/datadog-api-client-rust/pull/1697)
* doc ml obs Expose LLM Observability annotation endpoints [#1696](https://github.com/DataDog/datadog-api-client-rust/pull/1696)
* Add public OpenAPI spec for report schedule create and update [#1695](https://github.com/DataDog/datadog-api-client-rust/pull/1695)
* Add ListWorkflows endpoint to Workflow Automation [#1694](https://github.com/DataDog/datadog-api-client-rust/pull/1694)
* Add edited_before and viewed_before filters to ListDashboardsUsage [#1690](https://github.com/DataDog/datadog-api-client-rust/pull/1690)
* Add tag indexing rule APIs to v2 metrics spec [#1689](https://github.com/DataDog/datadog-api-client-rust/pull/1689)
* Add OpenAPI spec for global orgs endpoint [#1687](https://github.com/DataDog/datadog-api-client-rust/pull/1687)
* Add OpenAPI spec for sourcemap-admin public endpoints [#1685](https://github.com/DataDog/datadog-api-client-rust/pull/1685)
* RUM - Add OpenAPI spec for hardcoded retention filters [#1684](https://github.com/DataDog/datadog-api-client-rust/pull/1684)
* Add missing query parameter to CNM aggregated connections and DNS endpoints [#1683](https://github.com/DataDog/datadog-api-client-rust/pull/1683)
* Add RUM rate limit configuration v2 endpoints [#1682](https://github.com/DataDog/datadog-api-client-rust/pull/1682)
* Update ListVolumesByMetricName description for Metric Name Pricing [#1681](https://github.com/DataDog/datadog-api-client-rust/pull/1681)
* Add status-page resource to restriction policy API docs [#1679](https://github.com/DataDog/datadog-api-client-rust/pull/1679)
* Add public OpenAPI ops for Salesforce-incidents orgs and templates [#1678](https://github.com/DataDog/datadog-api-client-rust/pull/1678)
* Add partitioning_attributes and lookup_attributes to Log Archives spec [#1676](https://github.com/DataDog/datadog-api-client-rust/pull/1676)
* Add OpenAPI spec for security monitoring bulk convert rules endpoint [#1675](https://github.com/DataDog/datadog-api-client-rust/pull/1675)
* Add public OpenAPI ops for Webhooks OAuth2 client credentials [#1674](https://github.com/DataDog/datadog-api-client-rust/pull/1674)
* Add public OpenAPI ops for Statuspage account and URL settings [#1673](https://github.com/DataDog/datadog-api-client-rust/pull/1673)
* Add new Host Map widget infrastructure request type [#1672](https://github.com/DataDog/datadog-api-client-rust/pull/1672)
* Add public OpenAPI ops for Opsgenie accounts CRUD [#1671](https://github.com/DataDog/datadog-api-client-rust/pull/1671)
*  Allow llm-observability data source in formula event queries [#1669](https://github.com/DataDog/datadog-api-client-rust/pull/1669)
* Add OpenAPI spec for APM spans-public-api trace endpoints [#1667](https://github.com/DataDog/datadog-api-client-rust/pull/1667)
* Add DeleteSyncConfig OpenAPI endpoint for Storage Management [#1665](https://github.com/DataDog/datadog-api-client-rust/pull/1665)
* Add OpenAPI spec for OAuth2 client endpoints [#1664](https://github.com/DataDog/datadog-api-client-rust/pull/1664)
* Allow apm metrics data source for distribution histogram request [#1661](https://github.com/DataDog/datadog-api-client-rust/pull/1661)
* Add is_backfilled to our Status Pages degradations and maintenances API responses.  [#1657](https://github.com/DataDog/datadog-api-client-rust/pull/1657)
* Add OpenAPI for LLM Observability dataset export batch_update clone restore and records upload SSE [#1655](https://github.com/DataDog/datadog-api-client-rust/pull/1655)
* Add OpenAPI specs for secmon-public-api datasets endpoints [#1653](https://github.com/DataDog/datadog-api-client-rust/pull/1653)
* Add OpenAPI specs for static-analysis-api missing endpoints [#1651](https://github.com/DataDog/datadog-api-client-rust/pull/1651)
* RUM - add API endpoints for permanent retention filters [#1650](https://github.com/DataDog/datadog-api-client-rust/pull/1650)
* Add siem_12mo_retention and siem_6mo_retention to usage API [#1647](https://github.com/DataDog/datadog-api-client-rust/pull/1647)
* Add serverless_apps_dsm_fargate_tasks fields to usage metering API [#1646](https://github.com/DataDog/datadog-api-client-rust/pull/1646)
* Add Cloud Cost Management tag_metadata months endpoint [#1645](https://github.com/DataDog/datadog-api-client-rust/pull/1645)
* Add observability pipelines splunk HEC metrics destination [#1644](https://github.com/DataDog/datadog-api-client-rust/pull/1644)
* Add comparison to QueryValueWidgetRequest for surfacing the change indicator feature  [#1643](https://github.com/DataDog/datadog-api-client-rust/pull/1643)
* Support for In-App WAF policies operations [#1642](https://github.com/DataDog/datadog-api-client-rust/pull/1642)
* Add OpenAPI for LLM Observability dataset draft state and versions [#1640](https://github.com/DataDog/datadog-api-client-rust/pull/1640)
* Document LLM Observability org config endpoints [#1638](https://github.com/DataDog/datadog-api-client-rust/pull/1638)
* Add OpenAPI specs for app-builder blueprints, tags, and private query endpoints [#1637](https://github.com/DataDog/datadog-api-client-rust/pull/1637)
* Add OpenAPI spec for IDP entity integration configs [#1636](https://github.com/DataDog/datadog-api-client-rust/pull/1636)
* Add buffer support to remaining Observability Pipelines destinations [#1635](https://github.com/DataDog/datadog-api-client-rust/pull/1635)
* Add critical_query / critical_recovery_query to MonitorThresholds [#1634](https://github.com/DataDog/datadog-api-client-rust/pull/1634)
* Sync 'status_pages.yaml' files with backend [#1633](https://github.com/DataDog/datadog-api-client-rust/pull/1633)
* Add OpenAPI spec for v2 customer org disable endpoint [#1632](https://github.com/DataDog/datadog-api-client-rust/pull/1632)
* Add Annotations API v2 spec [#1631](https://github.com/DataDog/datadog-api-client-rust/pull/1631)
* Document LLM Observability LLM provider integration endpoints [#1629](https://github.com/DataDog/datadog-api-client-rust/pull/1629)
* Add ValidateAWSCCMConfig operation to AWS integration v2 spec [#1628](https://github.com/DataDog/datadog-api-client-rust/pull/1628)
* Add baselineUserLocationsDuration to Impossible Travel rule options [#1627](https://github.com/DataDog/datadog-api-client-rust/pull/1627)
* Add OpenAPI spec for RUM insight aggregation endpoints [#1625](https://github.com/DataDog/datadog-api-client-rust/pull/1625)
* Add OpenAPI definitions for path-param tag_description endpoints [#1624](https://github.com/DataDog/datadog-api-client-rust/pull/1624)
* Monitors Augmented Query Add Group By Source [#1623](https://github.com/DataDog/datadog-api-client-rust/pull/1623)
* Add mcp step subtype to synthetics multi-step api tests [#1622](https://github.com/DataDog/datadog-api-client-rust/pull/1622)
* Document Cloud SIEM Growth and Content owned endpoints [#1620](https://github.com/DataDog/datadog-api-client-rust/pull/1620)
* Add API fields for jobs_monitoring_orchestrators [#1618](https://github.com/DataDog/datadog-api-client-rust/pull/1618)
* Add OpenAPI specs for 36 undocumented case-rapid-api v2 endpoints [#1617](https://github.com/DataDog/datadog-api-client-rust/pull/1617)
* Document LLM Observability Experiments search endpoints [#1616](https://github.com/DataDog/datadog-api-client-rust/pull/1616)
* Add new metrics processors in Observability Pipelines [#1614](https://github.com/DataDog/datadog-api-client-rust/pull/1614)
* Add OpenAPI spec for Model Lab API v2 endpoints [#1613](https://github.com/DataDog/datadog-api-client-rust/pull/1613)
* Update observability pipelines databricks_zerobus destination endpoint fields to be secret [#1612](https://github.com/DataDog/datadog-api-client-rust/pull/1612)
* Add csm_host_pro hosts agentless scanners to usage metering API [#1611](https://github.com/DataDog/datadog-api-client-rust/pull/1611)
* Add Dashboards Usage v2 endpoints [#1610](https://github.com/DataDog/datadog-api-client-rust/pull/1610)
* observability pipelines add tls.verify_certificate field to multiple push sources [#1609](https://github.com/DataDog/datadog-api-client-rust/pull/1609)
* Update Synthetics downtime spec: gate write ops on default-settings and add monthly weekday positions [#1608](https://github.com/DataDog/datadog-api-client-rust/pull/1608)
* Allow cursor-based pagination to query extra page until collection is empty [#1607](https://github.com/DataDog/datadog-api-client-rust/pull/1607)
* Add TCP congestion signals to CNM aggregated connections spec [#1606](https://github.com/DataDog/datadog-api-client-rust/pull/1606)
* Add ListReferenceTableRows endpoint to Reference Tables [#1605](https://github.com/DataDog/datadog-api-client-rust/pull/1605)
* Cloud Cost Recommendations Search API [#1600](https://github.com/DataDog/datadog-api-client-rust/pull/1600)
* Add Cloud Cost Management tag_metadata endpoints [#1599](https://github.com/DataDog/datadog-api-client-rust/pull/1599)
* feat - Add data-jobs alert monitor type support [#1596](https://github.com/DataDog/datadog-api-client-rust/pull/1596)
* Add display_block interaction type to LLM Obs annotation queues [#1594](https://github.com/DataDog/datadog-api-client-rust/pull/1594)
* Add exclude-attribute processor to logs pipelines [#1584](https://github.com/DataDog/datadog-api-client-rust/pull/1584)
* Add missing scorecards OpenAPI specs [#1583](https://github.com/DataDog/datadog-api-client-rust/pull/1583)
* Adding valid tokens to Splunk and HTTP server source [#1579](https://github.com/DataDog/datadog-api-client-rust/pull/1579)
* Add escalation policy routing action with support hours and acknowledgment timeout to On-Call routing rules [#1562](https://github.com/DataDog/datadog-api-client-rust/pull/1562)
* Add created_at/modified_at to LLM Obs annotation queue interaction responses [#1506](https://github.com/DataDog/datadog-api-client-rust/pull/1506)

### Removed
* Remove deprecated incident services APIs (/api/v2/services) [#1750](https://github.com/DataDog/datadog-api-client-rust/pull/1750)
* Make fleet-automation clusters and instrumented_pods specs private [#1738](https://github.com/DataDog/datadog-api-client-rust/pull/1738)

### Changed
* Add DELETE user-binding endpoint to Microsoft Teams Integration spec [#1743](https://github.com/DataDog/datadog-api-client-rust/pull/1743)
* Add Google Chat organizations, delegated-user, and target-audience OpenAPI operations [#1719](https://github.com/DataDog/datadog-api-client-rust/pull/1719)
* Update param spec for GET experiments in LLM Observability [#1692](https://github.com/DataDog/datadog-api-client-rust/pull/1692)
* Add risk-scores entityID spec [#1686](https://github.com/DataDog/datadog-api-client-rust/pull/1686)
* Update PAT and SAT api spec [#1668](https://github.com/DataDog/datadog-api-client-rust/pull/1668)
* Rename Tiers for Org Group Policies and Remove Include Memberships Support [#1639](https://github.com/DataDog/datadog-api-client-rust/pull/1639)
* Document LLM Observability span search and data deletion endpoints [#1626](https://github.com/DataDog/datadog-api-client-rust/pull/1626)

### Deprecated
* Deprecate bulk tag config API endpoints [#1736](https://github.com/DataDog/datadog-api-client-rust/pull/1736)
* Move MuteFindings operation to private spec [#1727](https://github.com/DataDog/datadog-api-client-rust/pull/1727)

### Fixed
* Fix RUM casing in descriptions and summaries [#1698](https://github.com/DataDog/datadog-api-client-rust/pull/1698)
* Reconcile SIEM historical detections OpenAPI with current schema [#1656](https://github.com/DataDog/datadog-api-client-rust/pull/1656)
* security-monitoring - Change histsignals/search method from GET to POST [#1652](https://github.com/DataDog/datadog-api-client-rust/pull/1652)

## 0.31.0/2026-05-15

### Added
* Add Compliance Findings rule-based view endpoint to OpenAPI v2 [#1595](https://github.com/DataDog/datadog-api-client-rust/pull/1595)
* Add window[seconds] query parameter for look back [#1593](https://github.com/DataDog/datadog-api-client-rust/pull/1593)
* Add OpenAPI spec for cost-planning-api commitment program endpoints [#1591](https://github.com/DataDog/datadog-api-client-rust/pull/1591)
* Add regression fields to Error Tracking API responses [#1590](https://github.com/DataDog/datadog-api-client-rust/pull/1590)
* Add OpenAPI for Cloud Cost Management anomalies endpoints [#1588](https://github.com/DataDog/datadog-api-client-rust/pull/1588)
* Allow errors data source in formula event queries for dashboards [#1582](https://github.com/DataDog/datadog-api-client-rust/pull/1582)
* Document Cloud Cost Management v2 tags and tag_keys endpoints [#1581](https://github.com/DataDog/datadog-api-client-rust/pull/1581)
* Add OpenAPI definition for CCM ListCostTagDescriptions [#1578](https://github.com/DataDog/datadog-api-client-rust/pull/1578)
* Add OpenAPI spec for current user endpoints [#1574](https://github.com/DataDog/datadog-api-client-rust/pull/1574)
* Add state filter for Search Error Tracking Issues API [#1568](https://github.com/DataDog/datadog-api-client-rust/pull/1568)
* Add OpenAPI spec for email transport webhook intake [#1567](https://github.com/DataDog/datadog-api-client-rust/pull/1567)
* Add integration_type for Microsoft Teams to IncidentIntegrationMetadataAttributes [#1566](https://github.com/DataDog/datadog-api-client-rust/pull/1566)
* Add cross_org_uuids to v2 query endpoints [#1564](https://github.com/DataDog/datadog-api-client-rust/pull/1564)
* Add GKE Autopilot usage types to API documentation [#1559](https://github.com/DataDog/datadog-api-client-rust/pull/1559)
* Add session interaction type to LLM Observability API spec [#1558](https://github.com/DataDog/datadog-api-client-rust/pull/1558)
* Add OpenAPI spec for authn-validation /api/v2/validate endpoint [#1557](https://github.com/DataDog/datadog-api-client-rust/pull/1557)
* Add OpenAPI definitions for CCM status endpoints [#1556](https://github.com/DataDog/datadog-api-client-rust/pull/1556)
* Add style and sort to TreeMapWidgetRequest and sort to SunburstWidgetRequest for Dashboards [#1546](https://github.com/DataDog/datadog-api-client-rust/pull/1546)
* Add `compression_method` field to Log Archives [#1545](https://github.com/DataDog/datadog-api-client-rust/pull/1545)
* Cloud inventory api sync config endpoint documentation [#1544](https://github.com/DataDog/datadog-api-client-rust/pull/1544)
* Add Point Plot widget to dashboard API spec [#1542](https://github.com/DataDog/datadog-api-client-rust/pull/1542)
* Add backfilled degradation and maintenance endpoints to Status Pages [#1541](https://github.com/DataDog/datadog-api-client-rust/pull/1541)
* Add Cloud Cost Management ListCostOCIConfigs endpoint [#1540](https://github.com/DataDog/datadog-api-client-rust/pull/1540)
* Add Observability pipelines databricks_zerobus destination [#1534](https://github.com/DataDog/datadog-api-client-rust/pull/1534)
* Add infra_storage_mgmt_objects_count_avg fields to usage summary API [#1533](https://github.com/DataDog/datadog-api-client-rust/pull/1533)
* RUM - Add Source Map Intake API endpoint specification [#1532](https://github.com/DataDog/datadog-api-client-rust/pull/1532)
* Document bulk delete security monitoring rules endpoint [#1526](https://github.com/DataDog/datadog-api-client-rust/pull/1526)
* Add compliance_host to Agentless Scanning scan options [#1525](https://github.com/DataDog/datadog-api-client-rust/pull/1525)
* Add MuteSecurityFindings endpoint spec [#1519](https://github.com/DataDog/datadog-api-client-rust/pull/1519)
* Add OpenAPI documentation for Synthetics downtime endpoints [#1518](https://github.com/DataDog/datadog-api-client-rust/pull/1518)
* Add feature_flags_config_requests to usage summary API [#1486](https://github.com/DataDog/datadog-api-client-rust/pull/1486)
* Add specs for ListOrgsV2 and DeleteUserInvitations [#1468](https://github.com/DataDog/datadog-api-client-rust/pull/1468)
* Add infra_host_basic and eph_infra_host_basic to usage metering API [#1435](https://github.com/DataDog/datadog-api-client-rust/pull/1435)

### Changed
* Mark email transport webhook endpoint as private [#1586](https://github.com/DataDog/datadog-api-client-rust/pull/1586)
* Document Annotations label schema API for AI Observability [#1536](https://github.com/DataDog/datadog-api-client-rust/pull/1536)
* Security Monitoring - expand learningDuration and forgetAfter to support up to 30 days [#1492](https://github.com/DataDog/datadog-api-client-rust/pull/1492)

### Removed
* Remove deprecated incident teams endpoints [#1572](https://github.com/DataDog/datadog-api-client-rust/pull/1572)
* Remove deprecated allocation key fields from feature flags API [#1509](https://github.com/DataDog/datadog-api-client-rust/pull/1509)

### Fixed
* Widgets API - add complete create/update example for cloud_cost_summary [#1554](https://github.com/DataDog/datadog-api-client-rust/pull/1554)
* Fix Org Groups pagination response shape (meta.page + links) [#1547](https://github.com/DataDog/datadog-api-client-rust/pull/1547)
* Clarify metrics API query strings [#1537](https://github.com/DataDog/datadog-api-client-rust/pull/1537)

### Deprecated
* Update Status Pages API documentation to reflect deprecation of creating a published status page [#1522](https://github.com/DataDog/datadog-api-client-rust/pull/1522)

## 0.30.0/2026-04-24

### Changed
* Add GET OrgGroupPolicy and OrgGroupPolicyOverride, Add policy_type/enforcement_tier fields, Remove enforced_at field [#1521](https://github.com/DataDog/datadog-api-client-rust/pull/1521)
* Rename pat_uuid to pat_id and remove alias field from PAT spec [#1517](https://github.com/DataDog/datadog-api-client-rust/pull/1517)
* Add GET OrgGroupPolicy and OrgGroupPolicyOverride, Add policy_type/enforcement_tier fields, Remove enforced_at field [#1498](https://github.com/DataDog/datadog-api-client-rust/pull/1498)
* Rename pat_uuid to pat_id and remove alias field from PAT spec [#1495](https://github.com/DataDog/datadog-api-client-rust/pull/1495)
* Security Monitoring - Revert rename of historical job API endpoints to threat hunting [#1483](https://github.com/DataDog/datadog-api-client-rust/pull/1483)
* Update SearchFlakyTests endpoint documentation [#1457](https://github.com/DataDog/datadog-api-client-rust/pull/1457)
* Upgrade all dependencies [#1446](https://github.com/DataDog/datadog-api-client-rust/pull/1446)

### Removed
* Remove unsupported operators from CCM Custom Allocation Rules feature [#1511](https://github.com/DataDog/datadog-api-client-rust/pull/1511)

### Added
* Add us2.ddog-gov.com. [#1508](https://github.com/DataDog/datadog-api-client-rust/pull/1508)
* Add OpenAPI documentation for LLM Observability eval config CRUD endpoints [#1504](https://github.com/DataDog/datadog-api-client-rust/pull/1504)
* Add OpenAPI spec for v2 Synthetics test result endpoints [#1503](https://github.com/DataDog/datadog-api-client-rust/pull/1503)
* Document signals triage update endpoints [#1502](https://github.com/DataDog/datadog-api-client-rust/pull/1502)
* Security notifications - Add SAST and secret rule types [#1496](https://github.com/DataDog/datadog-api-client-rust/pull/1496)
* Add OpenAPI documentation for list and get indicators of compromise endpoints [#1493](https://github.com/DataDog/datadog-api-client-rust/pull/1493)
* Cloud SIEM - Document content packs SIEM endpoints [#1491](https://github.com/DataDog/datadog-api-client-rust/pull/1491)
* Add domain prefix filter query parameter to list status pages API [#1487](https://github.com/DataDog/datadog-api-client-rust/pull/1487)
* Add OpenAPI spec for Bits AI SRE investigations [#1482](https://github.com/DataDog/datadog-api-client-rust/pull/1482)
* Add API spec for security monitoring terraform export endpoints [#1481](https://github.com/DataDog/datadog-api-client-rust/pull/1481)
* Add team and assignee filters for Search Error Tracking Issues API [#1480](https://github.com/DataDog/datadog-api-client-rust/pull/1480)
* Add missing params to ListCustomCostsFiles [#1478](https://github.com/DataDog/datadog-api-client-rust/pull/1478)
* Add Product Analytics widget definitions [#1477](https://github.com/DataDog/datadog-api-client-rust/pull/1477)
* Add OpenAPI spec for Dashboard Secure Embed endpoints [#1476](https://github.com/DataDog/datadog-api-client-rust/pull/1476)
* Add fleet tracers, clusters, and instrumented pods endpoints [#1475](https://github.com/DataDog/datadog-api-client-rust/pull/1475)
* Add public POST/PATCH endpoints for Flaky Tests Management policies [#1474](https://github.com/DataDog/datadog-api-client-rust/pull/1474)
* Add CCM spend usage type breakdown fields [#1473](https://github.com/DataDog/datadog-api-client-rust/pull/1473)
* Adding all Observability Pipeline new hec_token related features into the api [#1471](https://github.com/DataDog/datadog-api-client-rust/pull/1471)
* Adding compression optional field to Amazon S3 source [#1467](https://github.com/DataDog/datadog-api-client-rust/pull/1467)
* Add Annotations endpoints [#1464](https://github.com/DataDog/datadog-api-client-rust/pull/1464)
* Add Org Groups API specification [#1463](https://github.com/DataDog/datadog-api-client-rust/pull/1463)
* Add unstable PUT /api/v2/anonymize_users endpoint [#1462](https://github.com/DataDog/datadog-api-client-rust/pull/1462)
* Add Obs Pipelines Elasticsearch metrics destination and new fields [#1456](https://github.com/DataDog/datadog-api-client-rust/pull/1456)
* Add OpenAPI spec for Bits AI SRE investigations [#1455](https://github.com/DataDog/datadog-api-client-rust/pull/1455)
* Add PAT/SAT management API endpoints [#1452](https://github.com/DataDog/datadog-api-client-rust/pull/1452)
* Add query type schemas for timeseries-query data sources [#1449](https://github.com/DataDog/datadog-api-client-rust/pull/1449)
* Add OpenAPI documentation for signal investigation queries and suggested actions endpoints [#1448](https://github.com/DataDog/datadog-api-client-rust/pull/1448)
* add api spec for feature flags allocations and exposure schedules endpoints [#1442](https://github.com/DataDog/datadog-api-client-rust/pull/1442)
* Add Publish and Unpublish API documentation for Status Pages [#1440](https://github.com/DataDog/datadog-api-client-rust/pull/1440)
* feat: add drag and drop as new synthetics browser step type  [#1436](https://github.com/DataDog/datadog-api-client-rust/pull/1436)
* Allow monitor notification rule on restriction policy [#1431](https://github.com/DataDog/datadog-api-client-rust/pull/1431)
* Add support for configuring Splunk sourcetype in Custom Destinations [#1419](https://github.com/DataDog/datadog-api-client-rust/pull/1419)
* Add OpenAPI documentation for scorecards endpoints [#1231](https://github.com/DataDog/datadog-api-client-rust/pull/1231)

### Fixed
* Add security_signals to SecurityMonitoringStandardDataSource [#1465](https://github.com/DataDog/datadog-api-client-rust/pull/1465)

## 0.29.0/2026-04-01

### Changed
* Add wasm32-unknown-unknown and wasm32-wasip2 build support [#1434](https://github.com/DataDog/datadog-api-client-rust/pull/1434)
* Add sample_attribute to log exclusion filter [#1399](https://github.com/DataDog/datadog-api-client-rust/pull/1399)
* Add tags and description fields to the logs nested pipeline type LogsPipelineProcessor [#1388](https://github.com/DataDog/datadog-api-client-rust/pull/1388)
* Update documentation for api/v2/metrics endpoint [#1379](https://github.com/DataDog/datadog-api-client-rust/pull/1379)
* Observability Pipelines - Updating descriptions and making the tags field optional not required [#1283](https://github.com/DataDog/datadog-api-client-rust/pull/1283)
* Fix Restriction Policies API documentation - add missing resource types [#1246](https://github.com/DataDog/datadog-api-client-rust/pull/1246)

### Added
* Add wasm32-unknown-unknown and wasm32-wasip2 build support [#1434](https://github.com/DataDog/datadog-api-client-rust/pull/1434)
* Add Synthetics test file upload and download endpoints [#1432](https://github.com/DataDog/datadog-api-client-rust/pull/1432)
* document v2 stable mcnulty-web-py3 endpoints [#1430](https://github.com/DataDog/datadog-api-client-rust/pull/1430)
* document synthetics API to retrieve fast test result [#1426](https://github.com/DataDog/datadog-api-client-rust/pull/1426)
* Add description field to widget definition schemas [#1408](https://github.com/DataDog/datadog-api-client-rust/pull/1408)
* Add Widgets API v2 OpenAPI spec [#1406](https://github.com/DataDog/datadog-api-client-rust/pull/1406)
* Add bulk triage endpoints for security monitoring signals [#1405](https://github.com/DataDog/datadog-api-client-rust/pull/1405)
* Add cost_aggregation parameter to GetEstimatedCostByOrg [#1400](https://github.com/DataDog/datadog-api-client-rust/pull/1400)
* Add new endpoints for Test Optimization settings for service [#1395](https://github.com/DataDog/datadog-api-client-rust/pull/1395)
* dashboards - Add DashboardTab schema and tabs property to Dashboard spec [#1393](https://github.com/DataDog/datadog-api-client-rust/pull/1393)
* Add WildcardWidgetDefinition to Dashboard spec [#1390](https://github.com/DataDog/datadog-api-client-rust/pull/1390)
* Add feature flags public api endpoints to api spec [#1386](https://github.com/DataDog/datadog-api-client-rust/pull/1386)
* Use openapi-transformer split mechanism for full spec generation [#1385](https://github.com/DataDog/datadog-api-client-rust/pull/1385)
* Add v2 deployment gates evaluation endpoints [#1384](https://github.com/DataDog/datadog-api-client-rust/pull/1384)
* Make datadog agent source address configurable in Observability Pipelines [#1380](https://github.com/DataDog/datadog-api-client-rust/pull/1380)
* Add OpenAPI documentation for keep_unmatched field in ocsf mapper processor  [#1376](https://github.com/DataDog/datadog-api-client-rust/pull/1376)
* Add Batch Rows Query Endpoint to Reference Tables API spec [#1373](https://github.com/DataDog/datadog-api-client-rust/pull/1373)
* Add apm_metrics query support to dashboard OpenAPI spec [#1370](https://github.com/DataDog/datadog-api-client-rust/pull/1370)
* Add Observability Pipelines Amazon S3 Generic destination [#1366](https://github.com/DataDog/datadog-api-client-rust/pull/1366)
* [OPA-4681] Update Public API for Splunk HEC destination indexed_fields [#1362](https://github.com/DataDog/datadog-api-client-rust/pull/1362)
* RUM - simplify cross-product sampling descriptions on rum-retention-filters API docs [#1324](https://github.com/DataDog/datadog-api-client-rust/pull/1324)
* Add `name_aliases` field to `PermissionAttributes` for `ListPermissions` endpoint [#1323](https://github.com/DataDog/datadog-api-client-rust/pull/1323)
* Add audit track to list of available org connections [#1320](https://github.com/DataDog/datadog-api-client-rust/pull/1320)
* Add partial hierarchy selection to team sync endpoints [#1315](https://github.com/DataDog/datadog-api-client-rust/pull/1315)
* Billing_plan field deprecation - correction start date [#1311](https://github.com/DataDog/datadog-api-client-rust/pull/1311)
* Add support for composite queries on monitor variables [#1309](https://github.com/DataDog/datadog-api-client-rust/pull/1309)
* Add ci_code_coverage_committers to usage API [#1307](https://github.com/DataDog/datadog-api-client-rust/pull/1307)
* Expose usage-attribution-types publicly and update attribution descriptions [#1306](https://github.com/DataDog/datadog-api-client-rust/pull/1306)
* Adds OpenTelemetry source support for metrics pipelines [#1305](https://github.com/DataDog/datadog-api-client-rust/pull/1305)
* Add Edge Devices Monitoring fields to usage summary API [#1298](https://github.com/DataDog/datadog-api-client-rust/pull/1298)
* Add new param to api/v2/metrics [#1297](https://github.com/DataDog/datadog-api-client-rust/pull/1297)
* Add Network Path fields to usage summary API [#1296](https://github.com/DataDog/datadog-api-client-rust/pull/1296)
* Add FormulaAndFunctionEventQueryGroupByFields schema to support flat group_by form [#1294](https://github.com/DataDog/datadog-api-client-rust/pull/1294)
* billing_plan field deprecation in billable-summary endpoint [#1289](https://github.com/DataDog/datadog-api-client-rust/pull/1289)
* Add OpenAPI spec for LLM Observability Experiments API [#1287](https://github.com/DataDog/datadog-api-client-rust/pull/1287)
* Add OCI support to Cloud Security Management Enterprise usage fields [#1282](https://github.com/DataDog/datadog-api-client-rust/pull/1282)
* Add bad events support in metric SLOs [#1280](https://github.com/DataDog/datadog-api-client-rust/pull/1280)
* Add missing persona_mapping endpoints [#1276](https://github.com/DataDog/datadog-api-client-rust/pull/1276)
* Adding Observability Pipelines Secret Management feature support [#1274](https://github.com/DataDog/datadog-api-client-rust/pull/1274)
* Workflow Automation - Add Form Trigger [#1273](https://github.com/DataDog/datadog-api-client-rust/pull/1273)
* Add Maintenances and minor updates to Status Pages API [#1271](https://github.com/DataDog/datadog-api-client-rust/pull/1271)
* Add OpenAPI spec for Change Management endpoints [#1265](https://github.com/DataDog/datadog-api-client-rust/pull/1265)
* Introduce api/v2/integration API endpoint [#1263](https://github.com/DataDog/datadog-api-client-rust/pull/1263)
* Add sort parameter to detection rules list endpoint [#1259](https://github.com/DataDog/datadog-api-client-rust/pull/1259)
* dashboards - Add DashboardTab schema and tabs property to Dashboard spec [#1257](https://github.com/DataDog/datadog-api-client-rust/pull/1257)
* Add public documentation on NDM interface tags endpoint [#1256](https://github.com/DataDog/datadog-api-client-rust/pull/1256)
* Add documentation for POST api/v2/incidents/import [#1252](https://github.com/DataDog/datadog-api-client-rust/pull/1252)
* Post an event v2 API - add a new enum value to links.category field and add pattern validation on changed_resource.name field [#1251](https://github.com/DataDog/datadog-api-client-rust/pull/1251)
* Add receives_permissions_from field to Roles API [#1245](https://github.com/DataDog/datadog-api-client-rust/pull/1245)
* Add new endpoints for Code Coverage summary information [#1244](https://github.com/DataDog/datadog-api-client-rust/pull/1244)
* Adding custom mapper support to Observability Pipelines OCSF Mapper [#1241](https://github.com/DataDog/datadog-api-client-rust/pull/1241)
* Add seats API v2 endpoints with error responses and required fields [#1240](https://github.com/DataDog/datadog-api-client-rust/pull/1240)
* Timeseries Request Style supports value labels field [#1230](https://github.com/DataDog/datadog-api-client-rust/pull/1230)
* Added support for Google Chat Organization Handles Public API [#1220](https://github.com/DataDog/datadog-api-client-rust/pull/1220)
* Add Network Path test endpoints to v2 spec [#1216](https://github.com/DataDog/datadog-api-client-rust/pull/1216)
* Add OpenAPI documentation for cloud-auth-config service [#1186](https://github.com/DataDog/datadog-api-client-rust/pull/1186)
* Add suppression sort by create date [#1171](https://github.com/DataDog/datadog-api-client-rust/pull/1171)
* Add specs for new ccm_config endpoints [#1152](https://github.com/DataDog/datadog-api-client-rust/pull/1152)
* Add Sankey widget definition to Dashboards api specs [#1130](https://github.com/DataDog/datadog-api-client-rust/pull/1130)

### Fixed
* Fix consistency issues in security monitoring signal triage routes [#1422](https://github.com/DataDog/datadog-api-client-rust/pull/1422)
* Add pageStart extension to case management pagination [#1412](https://github.com/DataDog/datadog-api-client-rust/pull/1412)
* Fix consistency issues in security monitoring signal triage routes [#1404](https://github.com/DataDog/datadog-api-client-rust/pull/1404)
* fix(MonitorThresholds): treat empty string as null for f64 threshold fields [#1292](https://github.com/DataDog/datadog-api-client-rust/pull/1292)
* Fix WidgetNewFixedSpan - timestamps are milliseconds not seconds [#1267](https://github.com/DataDog/datadog-api-client-rust/pull/1267)
* Increase validation limit on integration type [#1260](https://github.com/DataDog/datadog-api-client-rust/pull/1260)
* Add mandatory filter env parameter to APM services endpoint [#1250](https://github.com/DataDog/datadog-api-client-rust/pull/1250)

### Deprecated
* Deprecate ListVulnerabilities endpoint [#1402](https://github.com/DataDog/datadog-api-client-rust/pull/1402)
* Deprecate appsecspans datasource in SecurityMonitoringStandardDataSource [#1374](https://github.com/DataDog/datadog-api-client-rust/pull/1374)
* Mark legacy non-FnF query fields and WidgetEvent as deprecated in dashboard spec + update Distribuition docs [#1291](https://github.com/DataDog/datadog-api-client-rust/pull/1291)

## 0.28.0/2026-03-06

### Added
* Billing_plan field deprecation - correction start date [#1311](https://github.com/DataDog/datadog-api-client-rust/pull/1311)
* Add ci_code_coverage_committers to usage API [#1307](https://github.com/DataDog/datadog-api-client-rust/pull/1307)
* Expose usage-attribution-types publicly and update attribution descriptions [#1306](https://github.com/DataDog/datadog-api-client-rust/pull/1306)
* Add new param to api/v2/metrics [#1297](https://github.com/DataDog/datadog-api-client-rust/pull/1297)
* Add FormulaAndFunctionEventQueryGroupByFields schema to support flat group_by form [#1294](https://github.com/DataDog/datadog-api-client-rust/pull/1294)
* billing_plan field deprecation in billable-summary endpoint [#1289](https://github.com/DataDog/datadog-api-client-rust/pull/1289)
* Add OpenAPI spec for LLM Observability Experiments API [#1287](https://github.com/DataDog/datadog-api-client-rust/pull/1287)
* Add missing persona_mapping endpoints [#1276](https://github.com/DataDog/datadog-api-client-rust/pull/1276)
* Adding Observability Pipelines Secret Management feature support [#1274](https://github.com/DataDog/datadog-api-client-rust/pull/1274)
* Workflow Automation - Add Form Trigger [#1273](https://github.com/DataDog/datadog-api-client-rust/pull/1273)
* Add Maintenances and minor updates to Status Pages API [#1271](https://github.com/DataDog/datadog-api-client-rust/pull/1271)
* Add OpenAPI spec for Change Management endpoints [#1265](https://github.com/DataDog/datadog-api-client-rust/pull/1265)
* Introduce api/v2/integration API endpoint [#1263](https://github.com/DataDog/datadog-api-client-rust/pull/1263)
* Add sort parameter to detection rules list endpoint [#1259](https://github.com/DataDog/datadog-api-client-rust/pull/1259)
* Add public documentation on NDM interface tags endpoint [#1256](https://github.com/DataDog/datadog-api-client-rust/pull/1256)
* Add documentation for POST api/v2/incidents/import [#1252](https://github.com/DataDog/datadog-api-client-rust/pull/1252)
* Post an event v2 API - add a new enum value to links.category field and add pattern validation on changed_resource.name field [#1251](https://github.com/DataDog/datadog-api-client-rust/pull/1251)
* Add receives_permissions_from field to Roles API [#1245](https://github.com/DataDog/datadog-api-client-rust/pull/1245)
* Add new endpoints for Code Coverage summary information [#1244](https://github.com/DataDog/datadog-api-client-rust/pull/1244)
* [Workflow Automation] Add allowedValues to InputSchemaParameters [#1243](https://github.com/DataDog/datadog-api-client-rust/pull/1243)
* Cloud SIEM - Add instantaneousBaseline to anomaly detection options [#1242](https://github.com/DataDog/datadog-api-client-rust/pull/1242)
* Adding custom mapper support to Observability Pipelines OCSF Mapper [#1241](https://github.com/DataDog/datadog-api-client-rust/pull/1241)
* Add seats API v2 endpoints with error responses and required fields [#1240](https://github.com/DataDog/datadog-api-client-rust/pull/1240)
* Adding when full option to the Memory Buffer options as well [#1239](https://github.com/DataDog/datadog-api-client-rust/pull/1239)
* Add OpenAPI documentation for cache property in dedupe processor in observability pipelines  [#1237](https://github.com/DataDog/datadog-api-client-rust/pull/1237)
* Adding Buffer options to Observability Pipeline Destinations [#1228](https://github.com/DataDog/datadog-api-client-rust/pull/1228)
* Add Descriptions for OCI Integrations Endpoint OpenAPI Spec [#1222](https://github.com/DataDog/datadog-api-client-rust/pull/1222)
* Sync rum-replay endpoints with backend for public documentation [#1221](https://github.com/DataDog/datadog-api-client-rust/pull/1221)
* Added support for Google Chat Organization Handles Public API [#1220](https://github.com/DataDog/datadog-api-client-rust/pull/1220)
* Add Network Path test endpoints to v2 spec [#1216](https://github.com/DataDog/datadog-api-client-rust/pull/1216)
* Add OpenAPI documentation for security monitoring content packs endpoints [#1215](https://github.com/DataDog/datadog-api-client-rust/pull/1215)
* Create OpenAPI for incidents config postmortem templates [#1214](https://github.com/DataDog/datadog-api-client-rust/pull/1214)
* Add case-management-project resource type for restriction policies [#1210](https://github.com/DataDog/datadog-api-client-rust/pull/1210)
* Add OpenAPI documentation for case-rapid-api relationship endpoints [#1206](https://github.com/DataDog/datadog-api-client-rust/pull/1206)
* Add new products to usage API docs for ccm_spend_monitored_pro and ccm_spend_monitored_ent [#1203](https://github.com/DataDog/datadog-api-client-rust/pull/1203)
* Expose use_legacy_search_syntax flag in the Observability Pipelines API [#1200](https://github.com/DataDog/datadog-api-client-rust/pull/1200)
* Add Project and NotificationRule API specs for Case Management [#1199](https://github.com/DataDog/datadog-api-client-rust/pull/1199)
* Added spec for flex_logs_starter [#1198](https://github.com/DataDog/datadog-api-client-rust/pull/1198)
* Update api spec with additional monitor notification presets [#1197](https://github.com/DataDog/datadog-api-client-rust/pull/1197)
* Add public patch DORA deployment endpoint [#1194](https://github.com/DataDog/datadog-api-client-rust/pull/1194)
* Add On-Call Trigger to Workflow Automation Public API [#1191](https://github.com/DataDog/datadog-api-client-rust/pull/1191)
* Add UpdateFlakyTestState endpoint to Flaky Test Management API [#1189](https://github.com/DataDog/datadog-api-client-rust/pull/1189)
* Update api spec with additional monitor notification presets [#1187](https://github.com/DataDog/datadog-api-client-rust/pull/1187)
* Add OpenAPI documentation for cloud-auth-config service [#1186](https://github.com/DataDog/datadog-api-client-rust/pull/1186)
* Add order_by field to timeseries widget request schema [#1184](https://github.com/DataDog/datadog-api-client-rust/pull/1184)
* Add budget validation endpoints [#1183](https://github.com/DataDog/datadog-api-client-rust/pull/1183)
* Remove x-unstable property from security findings Jira issues endpoints [#1182](https://github.com/DataDog/datadog-api-client-rust/pull/1182)
* Add tags support to Logs Indexes API [#1181](https://github.com/DataDog/datadog-api-client-rust/pull/1181)
* Add OpenAPI specification for ServiceNow integration [#1180](https://github.com/DataDog/datadog-api-client-rust/pull/1180)
* Add support for routes in datadog logs destination [#1177](https://github.com/DataDog/datadog-api-client-rust/pull/1177)
* Create OpenAPI for HAMR endpoints [#1175](https://github.com/DataDog/datadog-api-client-rust/pull/1175)
* Create OpenAPI for incidents config global endpoints [#1174](https://github.com/DataDog/datadog-api-client-rust/pull/1174)
* Add Synthetics suites CRUD endpoints [#1173](https://github.com/DataDog/datadog-api-client-rust/pull/1173)
* Add suppression sort by create date [#1171](https://github.com/DataDog/datadog-api-client-rust/pull/1171)
* security_monitoring - Document rules bulk export [#1168](https://github.com/DataDog/datadog-api-client-rust/pull/1168)
* Adding datastream to Open Search destination and adding Auth Strategy for Observability Pipeline API [#1167](https://github.com/DataDog/datadog-api-client-rust/pull/1167)
* Add OpenAPI for entity risk score api  [#1166](https://github.com/DataDog/datadog-api-client-rust/pull/1166)
* Create OpenAPI for SLO status endpoint [#1165](https://github.com/DataDog/datadog-api-client-rust/pull/1165)
* Add Network Path Monitors to API Docs [#1159](https://github.com/DataDog/datadog-api-client-rust/pull/1159)
* Update metrics all-tags endpoint documentation [#1156](https://github.com/DataDog/datadog-api-client-rust/pull/1156)
* Add Status Pages API specs [#1146](https://github.com/DataDog/datadog-api-client-rust/pull/1146)
* Add `custom/rulesets` endpoints [#1140](https://github.com/DataDog/datadog-api-client-rust/pull/1140)
* Add suppressions to SensitiveDataScannerRule resource [#1122](https://github.com/DataDog/datadog-api-client-rust/pull/1122)
* Support decimal sample_rate for RUM retention filters [#1079](https://github.com/DataDog/datadog-api-client-rust/pull/1079)

### Fixed
* fix(MonitorThresholds): treat empty string as null for f64 threshold fields [#1292](https://github.com/DataDog/datadog-api-client-rust/pull/1292)
* Fix WidgetNewFixedSpan - timestamps are milliseconds not seconds [#1267](https://github.com/DataDog/datadog-api-client-rust/pull/1267)
* Increase validation limit on integration type [#1260](https://github.com/DataDog/datadog-api-client-rust/pull/1260)
* Add mandatory filter env parameter to APM services endpoint [#1250](https://github.com/DataDog/datadog-api-client-rust/pull/1250)
* Resolve issue where the go client cannot resolve between memoryBuffer and memoryBufferSize options [#1247](https://github.com/DataDog/datadog-api-client-rust/pull/1247)
* [CWS-5817] Add workload_activity rule type to OpenAPI spec [#1209](https://github.com/DataDog/datadog-api-client-rust/pull/1209)
* Modify api spec description of create postmortem attachment [#1208](https://github.com/DataDog/datadog-api-client-rust/pull/1208)
* Update some SDS status codes [#1162](https://github.com/DataDog/datadog-api-client-rust/pull/1162)
* Update api/v2/incidents/id/attachment endpoints documentation [#1132](https://github.com/DataDog/datadog-api-client-rust/pull/1132)

### Deprecated
* Mark legacy non-FnF query fields and WidgetEvent as deprecated in dashboard spec + update Distribuition docs [#1291](https://github.com/DataDog/datadog-api-client-rust/pull/1291)
* Mark restricted_roles as deprecated [#1164](https://github.com/DataDog/datadog-api-client-rust/pull/1164)

### Changed
* Make id required in patch status pages request schemas, id and attributes required in post/patch status pages request schemas [#1201](https://github.com/DataDog/datadog-api-client-rust/pull/1201)
* Fix GetBudget endpoint to return BudgetWithEntries instead of BudgetValidationRequest [#1190](https://github.com/DataDog/datadog-api-client-rust/pull/1190)
* Update permissions in docs api for apm retention filters [#1185](https://github.com/DataDog/datadog-api-client-rust/pull/1185)
* Vulnerabilities-SBOM endpoints GA - Remove `x-unstable` [#1169](https://github.com/DataDog/datadog-api-client-rust/pull/1169)
* Changed Metric SLO to support SLI specification [#1039](https://github.com/DataDog/datadog-api-client-rust/pull/1039)

## 0.27.0/2026-02-17

### Fixed
* Add mandatory filter env parameter to APM services endpoint [#1250](https://github.com/DataDog/datadog-api-client-rust/pull/1250)
* Resolve issue where the go client cannot resolve between memoryBuffer and memoryBufferSize options [#1247](https://github.com/DataDog/datadog-api-client-rust/pull/1247)
* [CWS-5817] Add workload_activity rule type to OpenAPI spec [#1209](https://github.com/DataDog/datadog-api-client-rust/pull/1209)
* Modify api spec description of create postmortem attachment [#1208](https://github.com/DataDog/datadog-api-client-rust/pull/1208)
* Update some SDS status codes [#1162](https://github.com/DataDog/datadog-api-client-rust/pull/1162)
* Update api/v2/incidents/id/attachment endpoints documentation [#1132](https://github.com/DataDog/datadog-api-client-rust/pull/1132)
* remove duplicate sync_enabled field for PATCH Reference Tables request schema [#1038](https://github.com/DataDog/datadog-api-client-rust/pull/1038)

### Added
* Add new endpoints for Code Coverage summary information [#1244](https://github.com/DataDog/datadog-api-client-rust/pull/1244)
* [Workflow Automation] Add allowedValues to InputSchemaParameters [#1243](https://github.com/DataDog/datadog-api-client-rust/pull/1243)
* Cloud SIEM - Add instantaneousBaseline to anomaly detection options [#1242](https://github.com/DataDog/datadog-api-client-rust/pull/1242)
* Adding when full option to the Memory Buffer options as well [#1239](https://github.com/DataDog/datadog-api-client-rust/pull/1239)
* Add OpenAPI documentation for cache property in dedupe processor in observability pipelines  [#1237](https://github.com/DataDog/datadog-api-client-rust/pull/1237)
* Adding Buffer options to Observability Pipeline Destinations [#1228](https://github.com/DataDog/datadog-api-client-rust/pull/1228)
* Add Descriptions for OCI Integrations Endpoint OpenAPI Spec [#1222](https://github.com/DataDog/datadog-api-client-rust/pull/1222)
* Sync rum-replay endpoints with backend for public documentation [#1221](https://github.com/DataDog/datadog-api-client-rust/pull/1221)
* Add OpenAPI documentation for security monitoring content packs endpoints [#1215](https://github.com/DataDog/datadog-api-client-rust/pull/1215)
* Create OpenAPI for incidents config postmortem templates [#1214](https://github.com/DataDog/datadog-api-client-rust/pull/1214)
* Add case-management-project resource type for restriction policies [#1210](https://github.com/DataDog/datadog-api-client-rust/pull/1210)
* Add OpenAPI documentation for case-rapid-api relationship endpoints [#1206](https://github.com/DataDog/datadog-api-client-rust/pull/1206)
* Add new products to usage API docs for ccm_spend_monitored_pro and ccm_spend_monitored_ent [#1203](https://github.com/DataDog/datadog-api-client-rust/pull/1203)
* Expose use_legacy_search_syntax flag in the Observability Pipelines API [#1200](https://github.com/DataDog/datadog-api-client-rust/pull/1200)
* Add Project and NotificationRule API specs for Case Management [#1199](https://github.com/DataDog/datadog-api-client-rust/pull/1199)
* Added spec for flex_logs_starter [#1198](https://github.com/DataDog/datadog-api-client-rust/pull/1198)
* Update api spec with additional monitor notification presets [#1197](https://github.com/DataDog/datadog-api-client-rust/pull/1197)
* Add public patch DORA deployment endpoint [#1194](https://github.com/DataDog/datadog-api-client-rust/pull/1194)
* Add On-Call Trigger to Workflow Automation Public API [#1191](https://github.com/DataDog/datadog-api-client-rust/pull/1191)
* Add UpdateFlakyTestState endpoint to Flaky Test Management API [#1189](https://github.com/DataDog/datadog-api-client-rust/pull/1189)
* Update api spec with additional monitor notification presets [#1187](https://github.com/DataDog/datadog-api-client-rust/pull/1187)
* Add order_by field to timeseries widget request schema [#1184](https://github.com/DataDog/datadog-api-client-rust/pull/1184)
* Add budget validation endpoints [#1183](https://github.com/DataDog/datadog-api-client-rust/pull/1183)
* Remove x-unstable property from security findings Jira issues endpoints [#1182](https://github.com/DataDog/datadog-api-client-rust/pull/1182)
* Add tags support to Logs Indexes API [#1181](https://github.com/DataDog/datadog-api-client-rust/pull/1181)
* Add OpenAPI specification for ServiceNow integration [#1180](https://github.com/DataDog/datadog-api-client-rust/pull/1180)
* Add support for routes in datadog logs destination [#1177](https://github.com/DataDog/datadog-api-client-rust/pull/1177)
* Create OpenAPI for HAMR endpoints [#1175](https://github.com/DataDog/datadog-api-client-rust/pull/1175)
* Create OpenAPI for incidents config global endpoints [#1174](https://github.com/DataDog/datadog-api-client-rust/pull/1174)
* Add Synthetics suites CRUD endpoints [#1173](https://github.com/DataDog/datadog-api-client-rust/pull/1173)
* security_monitoring - Document rules bulk export [#1168](https://github.com/DataDog/datadog-api-client-rust/pull/1168)
* Adding datastream to Open Search destination and adding Auth Strategy for Observability Pipeline API [#1167](https://github.com/DataDog/datadog-api-client-rust/pull/1167)
* Add OpenAPI for entity risk score api  [#1166](https://github.com/DataDog/datadog-api-client-rust/pull/1166)
* Create OpenAPI for SLO status endpoint [#1165](https://github.com/DataDog/datadog-api-client-rust/pull/1165)
* Add OpenAPI specification for collab-general service [#1161](https://github.com/DataDog/datadog-api-client-rust/pull/1161)
* Add missing incident attachments documentation [#1160](https://github.com/DataDog/datadog-api-client-rust/pull/1160)
* Add Network Path Monitors to API Docs [#1159](https://github.com/DataDog/datadog-api-client-rust/pull/1159)
* Update metrics all-tags endpoint documentation [#1156](https://github.com/DataDog/datadog-api-client-rust/pull/1156)
* Add subtest for synthetics multistep tests [#1151](https://github.com/DataDog/datadog-api-client-rust/pull/1151)
* feat - Add data-quality alert monitor type support [#1149](https://github.com/DataDog/datadog-api-client-rust/pull/1149)
* Add Status Pages API specs [#1146](https://github.com/DataDog/datadog-api-client-rust/pull/1146)
* Add a new end point that allows the SPA recommendation to be called without the shard parameter [#1142](https://github.com/DataDog/datadog-api-client-rust/pull/1142)
* Add `custom/rulesets` endpoints [#1140](https://github.com/DataDog/datadog-api-client-rust/pull/1140)
* Add Critical Assets specs to security_monitoring feature [#1138](https://github.com/DataDog/datadog-api-client-rust/pull/1138)
* Add new Observability Pipelines components [#1133](https://github.com/DataDog/datadog-api-client-rust/pull/1133)
* Add Synthetics suites CRUD endpoints [#1128](https://github.com/DataDog/datadog-api-client-rust/pull/1128)
* Specify accepted types for UpsertRows values [#1125](https://github.com/DataDog/datadog-api-client-rust/pull/1125)
* Add new bits_ai usage attribution type to Usage Attribution Public API Documentation [#1124](https://github.com/DataDog/datadog-api-client-rust/pull/1124)
* Add suppressions to SensitiveDataScannerRule resource [#1122](https://github.com/DataDog/datadog-api-client-rust/pull/1122)
* Add Product Analytics Server-Side Events API endpoint [#1119](https://github.com/DataDog/datadog-api-client-rust/pull/1119)
* Update /api/v2/cases endpoint to add custom attributes support [#1117](https://github.com/DataDog/datadog-api-client-rust/pull/1117)
* Add subtest for synthetics multistep tests [#1114](https://github.com/DataDog/datadog-api-client-rust/pull/1114)
* Add `query` param in rules list endpoint [#1106](https://github.com/DataDog/datadog-api-client-rust/pull/1106)
* Add Security Findings Public API beta endpoints [#1093](https://github.com/DataDog/datadog-api-client-rust/pull/1093)
* Added spec for flex_stored_logs [#1084](https://github.com/DataDog/datadog-api-client-rust/pull/1084)
* Support decimal sample_rate for RUM retention filters [#1079](https://github.com/DataDog/datadog-api-client-rust/pull/1079)
* Add bar chart widget to Dashboards API [#1065](https://github.com/DataDog/datadog-api-client-rust/pull/1065)
* Update distribution and heatmap's `markers` ,`num_buckets` properties and allowed request/query [#1064](https://github.com/DataDog/datadog-api-client-rust/pull/1064)
* Add region_filter_configs and is_global_location_enabled to v2 GCP API [#1057](https://github.com/DataDog/datadog-api-client-rust/pull/1057)
* Add documentation for synthetics global variable jsonpatch endpoint [#1043](https://github.com/DataDog/datadog-api-client-rust/pull/1043)

### Changed
* Make id required in patch status pages request schemas, id and attributes required in post/patch status pages request schemas [#1201](https://github.com/DataDog/datadog-api-client-rust/pull/1201)
* Fix GetBudget endpoint to return BudgetWithEntries instead of BudgetValidationRequest [#1190](https://github.com/DataDog/datadog-api-client-rust/pull/1190)
* Update permissions in docs api for apm retention filters [#1185](https://github.com/DataDog/datadog-api-client-rust/pull/1185)
* Vulnerabilities-SBOM endpoints GA - Remove `x-unstable` [#1169](https://github.com/DataDog/datadog-api-client-rust/pull/1169)
* Add pagination and sorting parameters on suppression list [#1153](https://github.com/DataDog/datadog-api-client-rust/pull/1153)
* Remove steps from certain expected synthetics api response [#1123](https://github.com/DataDog/datadog-api-client-rust/pull/1123)
* Changed Metric SLO to support SLI specification [#1039](https://github.com/DataDog/datadog-api-client-rust/pull/1039)

### Deprecated
* Mark restricted_roles as deprecated [#1164](https://github.com/DataDog/datadog-api-client-rust/pull/1164)
* Update docs for Security Finding API endpoints [#1147](https://github.com/DataDog/datadog-api-client-rust/pull/1147)

### Removed
* Revert - Update specs for AWS account updates and creation for CCM configs [#1136](https://github.com/DataDog/datadog-api-client-rust/pull/1136)

## 0.26.0/2026-01-15

### Added
* Add subtest for synthetics multistep tests [#1151](https://github.com/DataDog/datadog-api-client-rust/pull/1151)
* feat - Add data-quality alert monitor type support [#1149](https://github.com/DataDog/datadog-api-client-rust/pull/1149)
* Add a new end point that allows the SPA recommendation to be called without the shard parameter [#1142](https://github.com/DataDog/datadog-api-client-rust/pull/1142)
* Add Critical Assets specs to security_monitoring feature [#1138](https://github.com/DataDog/datadog-api-client-rust/pull/1138)
* Add new Observability Pipelines components [#1133](https://github.com/DataDog/datadog-api-client-rust/pull/1133)
* Specify accepted types for UpsertRows values [#1125](https://github.com/DataDog/datadog-api-client-rust/pull/1125)
* Add new bits_ai usage attribution type to Usage Attribution Public API Documentation [#1124](https://github.com/DataDog/datadog-api-client-rust/pull/1124)
* Add Product Analytics Server-Side Events API endpoint [#1119](https://github.com/DataDog/datadog-api-client-rust/pull/1119)
* Update /api/v2/cases endpoint to add custom attributes support [#1117](https://github.com/DataDog/datadog-api-client-rust/pull/1117)
* Add subtest for synthetics multistep tests [#1114](https://github.com/DataDog/datadog-api-client-rust/pull/1114)
* Documentation for team notifications API [#1113](https://github.com/DataDog/datadog-api-client-rust/pull/1113)
* Add `query` param in rules list endpoint [#1106](https://github.com/DataDog/datadog-api-client-rust/pull/1106)
* [RQ-7160] Add llm_spans and deprecate llm_observability [#1099](https://github.com/DataDog/datadog-api-client-rust/pull/1099)
* Add display_name to Observability Pipeline processors [#1097](https://github.com/DataDog/datadog-api-client-rust/pull/1097)
* Add a new includeDiscovered query parameter to Software Catalog APIs [#1094](https://github.com/DataDog/datadog-api-client-rust/pull/1094)
* Add Security Findings Public API beta endpoints [#1093](https://github.com/DataDog/datadog-api-client-rust/pull/1093)
* Add routes for managing On-Call user notification rules [#1092](https://github.com/DataDog/datadog-api-client-rust/pull/1092)
* Add anomaly detection options to security monitoring rules [#1090](https://github.com/DataDog/datadog-api-client-rust/pull/1090)
* Remove preview/unstable tags from GitHub team sync and connections endpoints [#1088](https://github.com/DataDog/datadog-api-client-rust/pull/1088)
* Added spec for flex_stored_logs [#1084](https://github.com/DataDog/datadog-api-client-rust/pull/1084)
* Update security finding triage specs [#1083](https://github.com/DataDog/datadog-api-client-rust/pull/1083)
* Add routes for managing On-Call user notification channels [#1078](https://github.com/DataDog/datadog-api-client-rust/pull/1078)
* Add host field to Post an event V2 API [#1076](https://github.com/DataDog/datadog-api-client-rust/pull/1076)
* Add `GET /api/v2/apm/services` endpoint to public documentation [#1073](https://github.com/DataDog/datadog-api-client-rust/pull/1073)
* Dashboards - Add semantic_mode support to FormulaAndFunctionMetricQueryDefinition [#1066](https://github.com/DataDog/datadog-api-client-rust/pull/1066)
* Add bar chart widget to Dashboards API [#1065](https://github.com/DataDog/datadog-api-client-rust/pull/1065)
* Update distribution and heatmap's `markers` ,`num_buckets` properties and allowed request/query [#1064](https://github.com/DataDog/datadog-api-client-rust/pull/1064)
* Cloud SIEM - Add instantaneousBaseline feature parameter. [#1063](https://github.com/DataDog/datadog-api-client-rust/pull/1063)
* Add new fields to usage metering api spec [#1061](https://github.com/DataDog/datadog-api-client-rust/pull/1061)
* Add region_filter_configs and is_global_location_enabled to v2 GCP API [#1057](https://github.com/DataDog/datadog-api-client-rust/pull/1057)
* update geomap widget definition about `conditional_format` and `text_formats` and view focus [#1055](https://github.com/DataDog/datadog-api-client-rust/pull/1055)
* On-Call Add positioned schedule policy target [#1051](https://github.com/DataDog/datadog-api-client-rust/pull/1051)
* Add documentation for synthetics global variable jsonpatch endpoint [#1043](https://github.com/DataDog/datadog-api-client-rust/pull/1043)
* Add new endpoint for listing rules for a gate [#1041](https://github.com/DataDog/datadog-api-client-rust/pull/1041)
* Add Row Update Endpoints to Reference Tables API spec [#1031](https://github.com/DataDog/datadog-api-client-rust/pull/1031)
* Add Support for Monitor Assets [#1012](https://github.com/DataDog/datadog-api-client-rust/pull/1012)

### Deprecated
* Update docs for Security Finding API endpoints [#1147](https://github.com/DataDog/datadog-api-client-rust/pull/1147)

### Removed
* Revert - Update specs for AWS account updates and creation for CCM configs [#1136](https://github.com/DataDog/datadog-api-client-rust/pull/1136)
* Tag security findings Jira endpoints as unstable [#1071](https://github.com/DataDog/datadog-api-client-rust/pull/1071)

### Changed
* Remove steps from certain expected synthetics api response [#1123](https://github.com/DataDog/datadog-api-client-rust/pull/1123)
* Mark Incident Impact Endpoints stable [#1089](https://github.com/DataDog/datadog-api-client-rust/pull/1089)
* Vulnerability Management - Update ListVulnerabilities endpoint query params and response schema [#1082](https://github.com/DataDog/datadog-api-client-rust/pull/1082)
* Update specs for AWS account updates and creation for CCM configs [#1075](https://github.com/DataDog/datadog-api-client-rust/pull/1075)
* Add documentation for GET, POST, PATCH, and DELETE api/v2/incidents/incident_id/attachments endpoints [#1068](https://github.com/DataDog/datadog-api-client-rust/pull/1068)
* add suppression version history [#1050](https://github.com/DataDog/datadog-api-client-rust/pull/1050)
* Add Security Finding Ticketing endpoints [#1045](https://github.com/DataDog/datadog-api-client-rust/pull/1045)
* Add processors groups to Observability Pipelines [#1010](https://github.com/DataDog/datadog-api-client-rust/pull/1010)

### Fixed
* Add field attribute to the Workload Protection hash action [#1046](https://github.com/DataDog/datadog-api-client-rust/pull/1046)
* remove duplicate sync_enabled field for PATCH Reference Tables request schema [#1038](https://github.com/DataDog/datadog-api-client-rust/pull/1038)

## 0.25.0/2026-01-08

### Added
* Add new bits_ai usage attribution type to Usage Attribution Public API Documentation [#1124](https://github.com/DataDog/datadog-api-client-rust/pull/1124)
* Add Product Analytics Server-Side Events API endpoint [#1119](https://github.com/DataDog/datadog-api-client-rust/pull/1119)
* Update /api/v2/cases endpoint to add custom attributes support [#1117](https://github.com/DataDog/datadog-api-client-rust/pull/1117)
* Documentation for team notifications API [#1113](https://github.com/DataDog/datadog-api-client-rust/pull/1113)
* [RQ-7160] Add llm_spans and deprecate llm_observability [#1099](https://github.com/DataDog/datadog-api-client-rust/pull/1099)
* Add display_name to Observability Pipeline processors [#1097](https://github.com/DataDog/datadog-api-client-rust/pull/1097)
* Add a new includeDiscovered query parameter to Software Catalog APIs [#1094](https://github.com/DataDog/datadog-api-client-rust/pull/1094)
* Add routes for managing On-Call user notification rules [#1092](https://github.com/DataDog/datadog-api-client-rust/pull/1092)
* Add anomaly detection options to security monitoring rules [#1090](https://github.com/DataDog/datadog-api-client-rust/pull/1090)
* Remove preview/unstable tags from GitHub team sync and connections endpoints [#1088](https://github.com/DataDog/datadog-api-client-rust/pull/1088)
* Added spec for flex_stored_logs [#1084](https://github.com/DataDog/datadog-api-client-rust/pull/1084)
* Update security finding triage specs [#1083](https://github.com/DataDog/datadog-api-client-rust/pull/1083)
* Add routes for managing On-Call user notification channels [#1078](https://github.com/DataDog/datadog-api-client-rust/pull/1078)
* Add host field to Post an event V2 API [#1076](https://github.com/DataDog/datadog-api-client-rust/pull/1076)
* Add `GET /api/v2/apm/services` endpoint to public documentation [#1073](https://github.com/DataDog/datadog-api-client-rust/pull/1073)
* Dashboards - Add semantic_mode support to FormulaAndFunctionMetricQueryDefinition [#1066](https://github.com/DataDog/datadog-api-client-rust/pull/1066)
* Cloud SIEM - Add instantaneousBaseline feature parameter. [#1063](https://github.com/DataDog/datadog-api-client-rust/pull/1063)
* Add new fields to usage metering api spec [#1061](https://github.com/DataDog/datadog-api-client-rust/pull/1061)
* update geomap widget definition about `conditional_format` and `text_formats` and view focus [#1055](https://github.com/DataDog/datadog-api-client-rust/pull/1055)
* On-Call Add positioned schedule policy target [#1051](https://github.com/DataDog/datadog-api-client-rust/pull/1051)
* Add documentation for synthetics global variable jsonpatch endpoint [#1043](https://github.com/DataDog/datadog-api-client-rust/pull/1043)
* Introduced new APIs to manage team hierarchy links [#1042](https://github.com/DataDog/datadog-api-client-rust/pull/1042)
* Add new endpoint for listing rules for a gate [#1041](https://github.com/DataDog/datadog-api-client-rust/pull/1041)
* Add Row Update Endpoints to Reference Tables API spec [#1031](https://github.com/DataDog/datadog-api-client-rust/pull/1031)
* Add Support for Monitor Assets [#1012](https://github.com/DataDog/datadog-api-client-rust/pull/1012)

### Changed
* Remove steps from certain expected synthetics api response [#1123](https://github.com/DataDog/datadog-api-client-rust/pull/1123)
* Mark Incident Impact Endpoints stable [#1089](https://github.com/DataDog/datadog-api-client-rust/pull/1089)
* Vulnerability Management - Update ListVulnerabilities endpoint query params and response schema [#1082](https://github.com/DataDog/datadog-api-client-rust/pull/1082)
* Update specs for AWS account updates and creation for CCM configs [#1075](https://github.com/DataDog/datadog-api-client-rust/pull/1075)
* Add documentation for GET, POST, PATCH, and DELETE api/v2/incidents/incident_id/attachments endpoints [#1068](https://github.com/DataDog/datadog-api-client-rust/pull/1068)
* add suppression version history [#1050](https://github.com/DataDog/datadog-api-client-rust/pull/1050)
* Add Security Finding Ticketing endpoints [#1045](https://github.com/DataDog/datadog-api-client-rust/pull/1045)
* Add processors groups to Observability Pipelines [#1010](https://github.com/DataDog/datadog-api-client-rust/pull/1010)

### Removed
* Tag security findings Jira endpoints as unstable [#1071](https://github.com/DataDog/datadog-api-client-rust/pull/1071)

### Fixed
* Add field attribute to the Workload Protection hash action [#1046](https://github.com/DataDog/datadog-api-client-rust/pull/1046)

## 0.24.0/2025-12-17

### Changed
* Mark Incident Impact Endpoints stable [#1089](https://github.com/DataDog/datadog-api-client-rust/pull/1089)
* Vulnerability Management - Update ListVulnerabilities endpoint query params and response schema [#1082](https://github.com/DataDog/datadog-api-client-rust/pull/1082)
* Update specs for AWS account updates and creation for CCM configs [#1075](https://github.com/DataDog/datadog-api-client-rust/pull/1075)
* add suppression version history [#1050](https://github.com/DataDog/datadog-api-client-rust/pull/1050)
* Add Security Finding Ticketing endpoints [#1045](https://github.com/DataDog/datadog-api-client-rust/pull/1045)
* Flatten file_metadata response schema to avoid OneOf unmarshaling issues [#1030](https://github.com/DataDog/datadog-api-client-rust/pull/1030)
* Add processors groups to Observability Pipelines [#1010](https://github.com/DataDog/datadog-api-client-rust/pull/1010)

### Added
* Update security finding triage specs [#1083](https://github.com/DataDog/datadog-api-client-rust/pull/1083)
* Add routes for managing On-Call user notification channels [#1078](https://github.com/DataDog/datadog-api-client-rust/pull/1078)
* Add host field to Post an event V2 API [#1076](https://github.com/DataDog/datadog-api-client-rust/pull/1076)
* Add `GET /api/v2/apm/services` endpoint to public documentation [#1073](https://github.com/DataDog/datadog-api-client-rust/pull/1073)
* Dashboards - Add semantic_mode support to FormulaAndFunctionMetricQueryDefinition [#1066](https://github.com/DataDog/datadog-api-client-rust/pull/1066)
* Cloud SIEM - Add instantaneousBaseline feature parameter. [#1063](https://github.com/DataDog/datadog-api-client-rust/pull/1063)
* Add new fields to usage metering api spec [#1061](https://github.com/DataDog/datadog-api-client-rust/pull/1061)
* update geomap widget definition about `conditional_format` and `text_formats` and view focus [#1055](https://github.com/DataDog/datadog-api-client-rust/pull/1055)
* On-Call Add positioned schedule policy target [#1051](https://github.com/DataDog/datadog-api-client-rust/pull/1051)
* Introduced new APIs to manage team hierarchy links [#1042](https://github.com/DataDog/datadog-api-client-rust/pull/1042)
* Add new endpoint for listing rules for a gate [#1041](https://github.com/DataDog/datadog-api-client-rust/pull/1041)
* Add Row Update Endpoints to Reference Tables API spec [#1031](https://github.com/DataDog/datadog-api-client-rust/pull/1031)
* Add incident management seats  to spec [#1028](https://github.com/DataDog/datadog-api-client-rust/pull/1028)
* Support provisioning teams from external sources [#1027](https://github.com/DataDog/datadog-api-client-rust/pull/1027)
* security_monitoring - Add signalOutput field to ThreatHuntingJobResponseAttributes schema [#1025](https://github.com/DataDog/datadog-api-client-rust/pull/1025)
* Add filter.scope to Monitor Notification Rules [#1022](https://github.com/DataDog/datadog-api-client-rust/pull/1022)
* Add suppression tags [#1016](https://github.com/DataDog/datadog-api-client-rust/pull/1016)
* Add Team Connection API Documentation [#1014](https://github.com/DataDog/datadog-api-client-rust/pull/1014)
* Add Support for Monitor Assets [#1012](https://github.com/DataDog/datadog-api-client-rust/pull/1012)
* Add new summary keys for new standalone billing dimensions [#1011](https://github.com/DataDog/datadog-api-client-rust/pull/1011)
* Add Bits AI Investigations and On-Call to  API specs [#1007](https://github.com/DataDog/datadog-api-client-rust/pull/1007)
* Add `PreviewCatalogEntities` [#1004](https://github.com/DataDog/datadog-api-client-rust/pull/1004)
* Sync 'audience_management.yaml' files with backend [#1002](https://github.com/DataDog/datadog-api-client-rust/pull/1002)
* Add api specs for deployment gates [#974](https://github.com/DataDog/datadog-api-client-rust/pull/974)
* Add last_login_time to Users v2 API [#960](https://github.com/DataDog/datadog-api-client-rust/pull/960)

### Removed
* Tag security findings Jira endpoints as unstable [#1071](https://github.com/DataDog/datadog-api-client-rust/pull/1071)

### Fixed
* Add field attribute to the Workload Protection hash action [#1046](https://github.com/DataDog/datadog-api-client-rust/pull/1046)
* obs_pipelines: make google auth optional [#1036](https://github.com/DataDog/datadog-api-client-rust/pull/1036)

### Deprecated
* [api-spec] Mark PATCH /api/v2/incidents/incident_id/attachments endpoint as deprecated [#1013](https://github.com/DataDog/datadog-api-client-rust/pull/1013)
* [METEXP-2068] Deprecate api/v1/search Endpoint [#1008](https://github.com/DataDog/datadog-api-client-rust/pull/1008)

## 0.23.0/2025-12-08

### Added
* On-Call Add positioned schedule policy target [#1051](https://github.com/DataDog/datadog-api-client-rust/pull/1051)
* Introduced new APIs to manage team hierarchy links [#1042](https://github.com/DataDog/datadog-api-client-rust/pull/1042)
* Add Row Update Endpoints to Reference Tables API spec [#1031](https://github.com/DataDog/datadog-api-client-rust/pull/1031)
* Add incident management seats  to spec [#1028](https://github.com/DataDog/datadog-api-client-rust/pull/1028)
* Support provisioning teams from external sources [#1027](https://github.com/DataDog/datadog-api-client-rust/pull/1027)
* security_monitoring - Add signalOutput field to ThreatHuntingJobResponseAttributes schema [#1025](https://github.com/DataDog/datadog-api-client-rust/pull/1025)
* Add filter.scope to Monitor Notification Rules [#1022](https://github.com/DataDog/datadog-api-client-rust/pull/1022)
* Add suppression tags [#1016](https://github.com/DataDog/datadog-api-client-rust/pull/1016)
* Add Team Connection API Documentation [#1014](https://github.com/DataDog/datadog-api-client-rust/pull/1014)
* Add Support for Monitor Assets [#1012](https://github.com/DataDog/datadog-api-client-rust/pull/1012)
* Add new summary keys for new standalone billing dimensions [#1011](https://github.com/DataDog/datadog-api-client-rust/pull/1011)

### Changed
* Add Security Finding Ticketing endpoints [#1045](https://github.com/DataDog/datadog-api-client-rust/pull/1045)
* Flatten file_metadata response schema to avoid OneOf unmarshaling issues [#1030](https://github.com/DataDog/datadog-api-client-rust/pull/1030)

### Fixed
* obs_pipelines: make google auth optional [#1036](https://github.com/DataDog/datadog-api-client-rust/pull/1036)

### Deprecated
* [api-spec] Mark PATCH /api/v2/incidents/incident_id/attachments endpoint as deprecated [#1013](https://github.com/DataDog/datadog-api-client-rust/pull/1013)

## 0.22.0/2025-11-14

### Added
* Add suppression tags [#1016](https://github.com/DataDog/datadog-api-client-rust/pull/1016)
* Add Team Connection API Documentation [#1014](https://github.com/DataDog/datadog-api-client-rust/pull/1014)
* Add new summary keys for new standalone billing dimensions [#1011](https://github.com/DataDog/datadog-api-client-rust/pull/1011)
* Add Bits AI Investigations and On-Call to  API specs [#1007](https://github.com/DataDog/datadog-api-client-rust/pull/1007)
* Add `PreviewCatalogEntities` [#1004](https://github.com/DataDog/datadog-api-client-rust/pull/1004)
* Sync 'audience_management.yaml' files with backend [#1002](https://github.com/DataDog/datadog-api-client-rust/pull/1002)
* Dashboards - Add on_call_events datasources [#1001](https://github.com/DataDog/datadog-api-client-rust/pull/1001)
* 📝 [LOGSAC-1298] Add logs-pipeline type to restriction policy OpenAPI spec [#995](https://github.com/DataDog/datadog-api-client-rust/pull/995)
* Security Monitoring - Update Signal Archive Reasons [#993](https://github.com/DataDog/datadog-api-client-rust/pull/993)
* Add endpoints for Software Composition Analysis [#990](https://github.com/DataDog/datadog-api-client-rust/pull/990)
* Add New Serverless Summary Entries to Api Spec [#981](https://github.com/DataDog/datadog-api-client-rust/pull/981)
* Add metric namespace config filters to V2 GCP API [#979](https://github.com/DataDog/datadog-api-client-rust/pull/979)

### Deprecated
* [api-spec] Mark PATCH /api/v2/incidents/incident_id/attachments endpoint as deprecated [#1013](https://github.com/DataDog/datadog-api-client-rust/pull/1013)
* [METEXP-2068] Deprecate api/v1/search Endpoint [#1008](https://github.com/DataDog/datadog-api-client-rust/pull/1008)

### Changed
* Rename historical job API endpoints to threat hunting [#991](https://github.com/DataDog/datadog-api-client-rust/pull/991)

## 0.21.0/2025-10-27

### Added
* Add endpoints for Software Composition Analysis [#990](https://github.com/DataDog/datadog-api-client-rust/pull/990)
* Add support for `Schema Processor` in `Logs Pipelines` [#973](https://github.com/DataDog/datadog-api-client-rust/pull/973)
* Add new DeleteAssignee endpoint to Error Tracking APIs [#968](https://github.com/DataDog/datadog-api-client-rust/pull/968)
* document agentless GCP scan options CRUD endpoints [#962](https://github.com/DataDog/datadog-api-client-rust/pull/962)
* Document `/api/v2/roles/templates`  [#952](https://github.com/DataDog/datadog-api-client-rust/pull/952)
* Add Reference Tables API spec [#951](https://github.com/DataDog/datadog-api-client-rust/pull/951)
* Add blockedRequestPatterns to synthetics browser test options [#945](https://github.com/DataDog/datadog-api-client-rust/pull/945)
* Add `BulkDeleteDatastoreItems` to Datastore API spec [#944](https://github.com/DataDog/datadog-api-client-rust/pull/944)
* Add some missing Workload Protection agent rule fields [#943](https://github.com/DataDog/datadog-api-client-rust/pull/943)
* Add AzureScanOptions to agentless scanning API [#941](https://github.com/DataDog/datadog-api-client-rust/pull/941)
* Add API Key ID to rum application response [#939](https://github.com/DataDog/datadog-api-client-rust/pull/939)

### Changed
* Include mention to new scanned-assets-metadata endpoint on container images v1 endpoint [#972](https://github.com/DataDog/datadog-api-client-rust/pull/972)
* Include mention to new scanned-assets-metadata endpoint on hosts v1 endpoint [#971](https://github.com/DataDog/datadog-api-client-rust/pull/971)
* security_monitoring - Add indexes to deprecate index in ruleQuery [#963](https://github.com/DataDog/datadog-api-client-rust/pull/963)
* Add support for vulnerability management - Add ListScannedAssetsMetadata new endpoint and update existing ones [#961](https://github.com/DataDog/datadog-api-client-rust/pull/961)
* Update description, operationId and examples for tag pipeline and custom allocation rules [#958](https://github.com/DataDog/datadog-api-client-rust/pull/958)

### Fixed
* Update the summary name for get a tag pipeline ruleset. [#969](https://github.com/DataDog/datadog-api-client-rust/pull/969)

## 0.20.0/2025-09-30

### Added
* Add API Key ID to rum application response [#939](https://github.com/DataDog/datadog-api-client-rust/pull/939)
* Add suppression list query string parameter [#938](https://github.com/DataDog/datadog-api-client-rust/pull/938)
* Add datastore trigger to workflows public API  [#935](https://github.com/DataDog/datadog-api-client-rust/pull/935)
* Add Google PubSub destination to the Observability Pipelines API [#925](https://github.com/DataDog/datadog-api-client-rust/pull/925)
* Add API spec for AWS Integrations standard and resource collection IAM permissions [#923](https://github.com/DataDog/datadog-api-client-rust/pull/923)
* Publish new incident impact APIs [#920](https://github.com/DataDog/datadog-api-client-rust/pull/920)
* Add product analytics to FormulaAndFunctionEventsDataSource [#918](https://github.com/DataDog/datadog-api-client-rust/pull/918)
* Add sequence detection to security monitoring rules [#914](https://github.com/DataDog/datadog-api-client-rust/pull/914)
* Add Query Parameters to ListOrgConnections Endpoint [#911](https://github.com/DataDog/datadog-api-client-rust/pull/911)
* Add Incident Notification Rules Public Spec [#906](https://github.com/DataDog/datadog-api-client-rust/pull/906)
* Update v1 and v2 GCP API specs to support `monitored_resource_configs` [#902](https://github.com/DataDog/datadog-api-client-rust/pull/902)
* Add last_used_at to application keys and date_last_used to api keys responses [#900](https://github.com/DataDog/datadog-api-client-rust/pull/900)
* Add Incident Notification Template Public Docs [#897](https://github.com/DataDog/datadog-api-client-rust/pull/897)
* Add Cross Org API to Open API specs [#896](https://github.com/DataDog/datadog-api-client-rust/pull/896)
* Add Public Delete Dora Events Endpoints [#895](https://github.com/DataDog/datadog-api-client-rust/pull/895)
* Update Get All Notification Rules API docs to include pagination, sorting, and filtering params [#894](https://github.com/DataDog/datadog-api-client-rust/pull/894)

### Fixed
* Remove any references to synthetics test suites [#930](https://github.com/DataDog/datadog-api-client-rust/pull/930)

### Changed
* Add tag pipeline, custom allocation rule and get cloud account by id for AWS/Azure/GCP configs APIs [#912](https://github.com/DataDog/datadog-api-client-rust/pull/912)

### Deprecated
* Promote unstable aws v2 APIs and deprecate v1 [#901](https://github.com/DataDog/datadog-api-client-rust/pull/901)

## 0.19.0/2025-09-15

### Added
* Add Query Parameters to ListOrgConnections Endpoint [#911](https://github.com/DataDog/datadog-api-client-rust/pull/911)
* Add Incident Notification Rules Public Spec [#906](https://github.com/DataDog/datadog-api-client-rust/pull/906)
* Update v1 and v2 GCP API specs to support `monitored_resource_configs` [#902](https://github.com/DataDog/datadog-api-client-rust/pull/902)
* Add Incident Notification Template Public Docs [#897](https://github.com/DataDog/datadog-api-client-rust/pull/897)
* Add Cross Org API to Open API specs [#896](https://github.com/DataDog/datadog-api-client-rust/pull/896)
* Update Get All Notification Rules API docs to include pagination, sorting, and filtering params [#894](https://github.com/DataDog/datadog-api-client-rust/pull/894)
* Add readonly ID of synthetics test steps [#891](https://github.com/DataDog/datadog-api-client-rust/pull/891)
* Create Cloud SIEM histsignals endpoints [#890](https://github.com/DataDog/datadog-api-client-rust/pull/890)
* Security Monitoring - Validation Endpoint for Suppressions [#887](https://github.com/DataDog/datadog-api-client-rust/pull/887)
* Security Monitoring - Related Suppressions for a Rule [#884](https://github.com/DataDog/datadog-api-client-rust/pull/884)
* Add action datastore API [#882](https://github.com/DataDog/datadog-api-client-rust/pull/882)
* Extend Widget time schema with support for hide_incomplete_cost_data [#874](https://github.com/DataDog/datadog-api-client-rust/pull/874)
* Add SDS rule `should_save_match` field [#872](https://github.com/DataDog/datadog-api-client-rust/pull/872)
* Add spec for Agentless GetAwsScanOptions [#869](https://github.com/DataDog/datadog-api-client-rust/pull/869)
* Add Cross Org API to Open API specs [#867](https://github.com/DataDog/datadog-api-client-rust/pull/867)
* Add DNAP Spark Pod Autosizing service to API client [#863](https://github.com/DataDog/datadog-api-client-rust/pull/863)
* Add version parameter to synthetic test trigger ci endpoint [#862](https://github.com/DataDog/datadog-api-client-rust/pull/862)

### Deprecated
* Promote unstable aws v2 APIs and deprecate v1 [#901](https://github.com/DataDog/datadog-api-client-rust/pull/901)

### Fixed
* Security Monitoring - Fix payload of Validation Endpoint for Suppressions [#892](https://github.com/DataDog/datadog-api-client-rust/pull/892)

### Changed
* Allow to send batches of events in pipelines API [#885](https://github.com/DataDog/datadog-api-client-rust/pull/885)
* Update public cost permissions [#871](https://github.com/DataDog/datadog-api-client-rust/pull/871)

## 0.18.0/2025-09-09

### Added
* Add Incident Notification Template Public Docs [#897](https://github.com/DataDog/datadog-api-client-rust/pull/897)
* Add Cross Org API to Open API specs [#896](https://github.com/DataDog/datadog-api-client-rust/pull/896)
* Update Get All Notification Rules API docs to include pagination, sorting, and filtering params [#894](https://github.com/DataDog/datadog-api-client-rust/pull/894)
* Add readonly ID of synthetics test steps [#891](https://github.com/DataDog/datadog-api-client-rust/pull/891)
* Create Cloud SIEM histsignals endpoints [#890](https://github.com/DataDog/datadog-api-client-rust/pull/890)
* Security Monitoring - Validation Endpoint for Suppressions [#887](https://github.com/DataDog/datadog-api-client-rust/pull/887)
* Security Monitoring - Related Suppressions for a Rule [#884](https://github.com/DataDog/datadog-api-client-rust/pull/884)
* Extend Widget time schema with support for hide_incomplete_cost_data [#874](https://github.com/DataDog/datadog-api-client-rust/pull/874)
* Add SDS rule `should_save_match` field [#872](https://github.com/DataDog/datadog-api-client-rust/pull/872)
* Add spec for Agentless GetAwsScanOptions [#869](https://github.com/DataDog/datadog-api-client-rust/pull/869)
* Add Cross Org API to Open API specs [#867](https://github.com/DataDog/datadog-api-client-rust/pull/867)
* Add DNAP Spark Pod Autosizing service to API client [#863](https://github.com/DataDog/datadog-api-client-rust/pull/863)
* Add version parameter to synthetic test trigger ci endpoint [#862](https://github.com/DataDog/datadog-api-client-rust/pull/862)
* Document Error Tracking public APIs [#859](https://github.com/DataDog/datadog-api-client-rust/pull/859)
* Add docs for 404 not found error in cost-onboarding-api [#854](https://github.com/DataDog/datadog-api-client-rust/pull/854)
* Adds async Scorecard outcomes batch update endpoint [#844](https://github.com/DataDog/datadog-api-client-rust/pull/844)

### Fixed
* Security Monitoring - Fix payload of Validation Endpoint for Suppressions [#892](https://github.com/DataDog/datadog-api-client-rust/pull/892)
* [CCA-938][CCC-883] Audit existing CCM endpoints in OpenAPI spec [#849](https://github.com/DataDog/datadog-api-client-rust/pull/849)
* Add enum Dataset type to Dataset API spec [#847](https://github.com/DataDog/datadog-api-client-rust/pull/847)

### Changed
* Update public cost permissions [#871](https://github.com/DataDog/datadog-api-client-rust/pull/871)
* Add Product Scales support to RUM v2 Applications API [#852](https://github.com/DataDog/datadog-api-client-rust/pull/852)

## 0.17.0/2025-08-12

### Added
* Add Flex_Logs_Compute_XL to API Spec [#833](https://github.com/DataDog/datadog-api-client-rust/pull/833)
* Support Host and IaC finding types in security notifications  [#832](https://github.com/DataDog/datadog-api-client-rust/pull/832)
* New keys for summary public endpoint for Event Management Correlation product [#828](https://github.com/DataDog/datadog-api-client-rust/pull/828)
* Add log autosubscription tag filters config to aws v2 API [#824](https://github.com/DataDog/datadog-api-client-rust/pull/824)
* Extended List Findings API to expose resource related Private IP Addresses to details [#817](https://github.com/DataDog/datadog-api-client-rust/pull/817)
* update metrics.yaml for ListMetricAssets and include Dashboard info [#812](https://github.com/DataDog/datadog-api-client-rust/pull/812)
* Support Cloud SIEM scheduled rules in API client [#809](https://github.com/DataDog/datadog-api-client-rust/pull/809)
* Uncomment edit dataset block, add dataset limitations into endpoint descriptions  [#807](https://github.com/DataDog/datadog-api-client-rust/pull/807)
* Add `text` field in synthetics search endpoint [#806](https://github.com/DataDog/datadog-api-client-rust/pull/806)
* Adding all action connection types to public API [#805](https://github.com/DataDog/datadog-api-client-rust/pull/805)
* Document case management attributes endpoints [#803](https://github.com/DataDog/datadog-api-client-rust/pull/803)
* add AP2 endpoint for On-Call Paging [#800](https://github.com/DataDog/datadog-api-client-rust/pull/800)
* Flag IP case action [#798](https://github.com/DataDog/datadog-api-client-rust/pull/798)
* Add DNS specs for Cloud Network Monitoring API [#796](https://github.com/DataDog/datadog-api-client-rust/pull/796)
* Adding Datadog Connection to Connection API [#790](https://github.com/DataDog/datadog-api-client-rust/pull/790)

### Fixed
* Split Dataset into separate request and response objects, mark unstable [#816](https://github.com/DataDog/datadog-api-client-rust/pull/816)
* Disables some tests to avoid fails as the service is disabled [#811](https://github.com/DataDog/datadog-api-client-rust/pull/811)
* OP make 'support_rules' field in parse_grok processor optional [#801](https://github.com/DataDog/datadog-api-client-rust/pull/801)

### Deprecated
* Deprecate signals triage v1 endpoints [#813](https://github.com/DataDog/datadog-api-client-rust/pull/813)

## 0.16.0/2025-07-14

### Added
* Add Datasets API to Open API Spec  [#777](https://github.com/DataDog/datadog-api-client-rust/pull/777)
* Add support for vulnerability management - GetSBOMsList new endpoint and update existing ones [#776](https://github.com/DataDog/datadog-api-client-rust/pull/776)
* Add spreadsheet to restriction_policy specs [#770](https://github.com/DataDog/datadog-api-client-rust/pull/770)
* Adds missing /api/v1/synthetics/tests/search spec [#764](https://github.com/DataDog/datadog-api-client-rust/pull/764)
* Add API spec for AWS Integrations IAM permissions [#758](https://github.com/DataDog/datadog-api-client-rust/pull/758)
* New keys added for multiple products [#756](https://github.com/DataDog/datadog-api-client-rust/pull/756)
* Add extractFromEmailBody step for synthetics browser test [#753](https://github.com/DataDog/datadog-api-client-rust/pull/753)
* Add support for `Array Processor` in `Logs Pipelines` [#751](https://github.com/DataDog/datadog-api-client-rust/pull/751)
* Update Incident API specs to include `is_test` in `POST /incidents` and incidents response [#744](https://github.com/DataDog/datadog-api-client-rust/pull/744)
* Add App Key Registration API  [#738](https://github.com/DataDog/datadog-api-client-rust/pull/738)

### Changed
* Update template variable schemas with type field in dashboards and shared dashboards endpoints for group by template variables [#752](https://github.com/DataDog/datadog-api-client-rust/pull/752)
* Update events intake specs for v2 Events post endpoint [#745](https://github.com/DataDog/datadog-api-client-rust/pull/745)

### Fixed
* Synthetics mobile test `message` field is now required [#750](https://github.com/DataDog/datadog-api-client-rust/pull/750)

### Removed
* Remove caseIndex from historical jobs api spec [#749](https://github.com/DataDog/datadog-api-client-rust/pull/749)

## 0.15.0/2025-06-30

### Fixed
* Synthetics mobile test `message` field is now required [#750](https://github.com/DataDog/datadog-api-client-rust/pull/750)
* Make dns port be string and number [#734](https://github.com/DataDog/datadog-api-client-rust/pull/734)
* Fix basic auth requirements [#731](https://github.com/DataDog/datadog-api-client-rust/pull/731)
* Add support for the api_security detection rule type [#726](https://github.com/DataDog/datadog-api-client-rust/pull/726)

### Security
* Remove caseIndex from historical jobs api spec [#749](https://github.com/DataDog/datadog-api-client-rust/pull/749)

### Changed
* Update events intake specs for v2 Events post endpoint [#745](https://github.com/DataDog/datadog-api-client-rust/pull/745)
* Update events intake specs for v2 Events post endpoint [#707](https://github.com/DataDog/datadog-api-client-rust/pull/707)
* Add billing read permission [#702](https://github.com/DataDog/datadog-api-client-rust/pull/702)

### Added
* Update Incident API specs to include `is_test` in `POST /incidents` and incidents response [#744](https://github.com/DataDog/datadog-api-client-rust/pull/744)
* Add App Key Registration API  [#738](https://github.com/DataDog/datadog-api-client-rust/pull/738)
* Microsoft Sentinel Public API support [#729](https://github.com/DataDog/datadog-api-client-rust/pull/729)
* Add the AP2 datacenter. [#727](https://github.com/DataDog/datadog-api-client-rust/pull/727)
* Add custom fields to Rule update/validate API public documentation. [#718](https://github.com/DataDog/datadog-api-client-rust/pull/718)
* Add hash field to actions in CWS agent rules [#715](https://github.com/DataDog/datadog-api-client-rust/pull/715)

### Deprecated
* Deprecate SLO metadata fields in api spec [#700](https://github.com/DataDog/datadog-api-client-rust/pull/700)

## 0.14.0/2025-06-24

### Fixed
* Fix basic auth requirements [#731](https://github.com/DataDog/datadog-api-client-rust/pull/731)
* Add support for the api_security detection rule type [#726](https://github.com/DataDog/datadog-api-client-rust/pull/726)

### Added
* Microsoft Sentinel Public API support [#729](https://github.com/DataDog/datadog-api-client-rust/pull/729)
* Add the AP2 datacenter. [#727](https://github.com/DataDog/datadog-api-client-rust/pull/727)
* Add custom fields to Rule update/validate API public documentation. [#718](https://github.com/DataDog/datadog-api-client-rust/pull/718)
* Add hash field to actions in CWS agent rules [#715](https://github.com/DataDog/datadog-api-client-rust/pull/715)
* Add `form` field for `multipart/form-data` HTTP API tests [#698](https://github.com/DataDog/datadog-api-client-rust/pull/698)
* SDCD-1142: adding `custom_tags` optional attribute to DORA API spec [#697](https://github.com/DataDog/datadog-api-client-rust/pull/697)
* Add sampling fields to SDS spec [#693](https://github.com/DataDog/datadog-api-client-rust/pull/693)
* Add new endpoint to upsert/list/delete custom kinds [#692](https://github.com/DataDog/datadog-api-client-rust/pull/692)
* Add spec for team on-call endpoint [#690](https://github.com/DataDog/datadog-api-client-rust/pull/690)

### Changed
* Update events intake specs for v2 Events post endpoint [#707](https://github.com/DataDog/datadog-api-client-rust/pull/707)
* Add billing read permission [#702](https://github.com/DataDog/datadog-api-client-rust/pull/702)

## 0.13.0/2025-06-23

### Fixed
* Fix basic auth requirements [#731](https://github.com/DataDog/datadog-api-client-rust/pull/731)
* Add support for the api_security detection rule type [#726](https://github.com/DataDog/datadog-api-client-rust/pull/726)

### Added
* Microsoft Sentinel Public API support [#729](https://github.com/DataDog/datadog-api-client-rust/pull/729)
* Add custom fields to Rule update/validate API public documentation. [#718](https://github.com/DataDog/datadog-api-client-rust/pull/718)
* Add hash field to actions in CWS agent rules [#715](https://github.com/DataDog/datadog-api-client-rust/pull/715)
* Add `form` field for `multipart/form-data` HTTP API tests [#698](https://github.com/DataDog/datadog-api-client-rust/pull/698)
* SDCD-1142: adding `custom_tags` optional attribute to DORA API spec [#697](https://github.com/DataDog/datadog-api-client-rust/pull/697)
* Add sampling fields to SDS spec [#693](https://github.com/DataDog/datadog-api-client-rust/pull/693)
* Add new endpoint to upsert/list/delete custom kinds [#692](https://github.com/DataDog/datadog-api-client-rust/pull/692)
* Add spec for team on-call endpoint [#690](https://github.com/DataDog/datadog-api-client-rust/pull/690)

### Changed
* Update events intake specs for v2 Events post endpoint [#707](https://github.com/DataDog/datadog-api-client-rust/pull/707)
* Add billing read permission [#702](https://github.com/DataDog/datadog-api-client-rust/pull/702)

## 0.12.0/2025-06-16

### Changed
* Add billing read permission [#702](https://github.com/DataDog/datadog-api-client-rust/pull/702)
* Update DORA endpoints [#682](https://github.com/DataDog/datadog-api-client-rust/pull/682)

### Added
* Add `form` field for `multipart/form-data` HTTP API tests [#698](https://github.com/DataDog/datadog-api-client-rust/pull/698)
* Add new endpoint to upsert/list/delete custom kinds [#692](https://github.com/DataDog/datadog-api-client-rust/pull/692)
* Add spec for team on-call endpoint [#690](https://github.com/DataDog/datadog-api-client-rust/pull/690)
* Add support for Datadog Events as a data source for rules [#670](https://github.com/DataDog/datadog-api-client-rust/pull/670)
* Add public APIs to search DORA events [#668](https://github.com/DataDog/datadog-api-client-rust/pull/668)
* Add support for all subtypes in multistep steps [#665](https://github.com/DataDog/datadog-api-client-rust/pull/665)
* Added new optional field definition to include more detail in findings for '/api/v2/posture_management/findings'  [#663](https://github.com/DataDog/datadog-api-client-rust/pull/663)
* Exposing set action on Terraform V2 [#662](https://github.com/DataDog/datadog-api-client-rust/pull/662)
* Add monitor draft status field [#661](https://github.com/DataDog/datadog-api-client-rust/pull/661)

### Fixed
* add `include` parameter to On-Call team rules test [#675](https://github.com/DataDog/datadog-api-client-rust/pull/675)
* fix On-Call spec [#667](https://github.com/DataDog/datadog-api-client-rust/pull/667)

## 0.11.0/2025-05-28

### Fixed
* add `include` parameter to On-Call team rules test [#675](https://github.com/DataDog/datadog-api-client-rust/pull/675)
* fix On-Call spec [#667](https://github.com/DataDog/datadog-api-client-rust/pull/667)
* Fix incorrect pattern for url [#651](https://github.com/DataDog/datadog-api-client-rust/pull/651)
* Make metadata optional for GCS destination [#641](https://github.com/DataDog/datadog-api-client-rust/pull/641)
* Remove isReadOnly default when creating dashboards [#640](https://github.com/DataDog/datadog-api-client-rust/pull/640)
* Make assertion target be int or string [#637](https://github.com/DataDog/datadog-api-client-rust/pull/637)

### Added
* Add support for Datadog Events as a data source for rules [#670](https://github.com/DataDog/datadog-api-client-rust/pull/670)
* Add public APIs to search DORA events [#668](https://github.com/DataDog/datadog-api-client-rust/pull/668)
* Adding endpoints to manage Resource Evaluation Filters [#658](https://github.com/DataDog/datadog-api-client-rust/pull/658)
* Add Sev0 as a supported incident severity [#654](https://github.com/DataDog/datadog-api-client-rust/pull/654)
* Share timerestriction object [#650](https://github.com/DataDog/datadog-api-client-rust/pull/650)
* add On-Call Paging spec [#644](https://github.com/DataDog/datadog-api-client-rust/pull/644)
* Add pagination method for NDM ListDevices. [#638](https://github.com/DataDog/datadog-api-client-rust/pull/638)

## 0.10.1 / 2025-04-14

### Fixed
* Fix get_operation_host by @therve in https://github.com/DataDog/datadog-api-client-rust/pull/558
* Change `type` to enum to discriminate included items in the response of `ListCatalogEntity` by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/568
* Deprecate options from logs aggregate API public spec by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/576
* change a category in enum for datadog_appsec_waf_custom_rule by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/570
### Added
* Add datasource to job definition for security monitoring  by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/563
* Include new rum types in Usage_metering Yaml by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/566
* Adding new UT apm_error_events keys in summary endpoint by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/560
* Add more triggers for workflow automation by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/571
* Add specs for Cloud Network Monitoring API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/580
* Add more Security Monitoring Data Source enum values by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/575
* Add componentOf field to Service, Queue, and Datastore V3 Software Catalog definitions by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/578
* Add 'mute_buttons' argument to slack channel definition by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/581
* Add Observability Pipelines API  by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/586
* add rum slo bugfix by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/589
* Add trace_rate support to APM retention filter APIs by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/593
* Update NDM GetInterfaces documentation to add ip_addresses attribute by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/592
* Add assertRequests browser step type by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/597
* Add user behavior case actions in API spec by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/596
### Changed
* Remove OpenAPI enum enforcement of Service Definition v2dot2 type field from service definition endpoint by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/564
* Add on-call schedules endpoint by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/584

## New Contributors
* @therve made their first contribution in https://github.com/DataDog/datadog-api-client-rust/pull/558

**Full Changelog**: https://github.com/DataDog/datadog-api-client-rust/compare/0.9.1...v0.10.1

## 0.9.1 / 2025-03-11

### Changed
* Remove meta from RUM retention filters APIs by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/556


**Full Changelog**: https://github.com/DataDog/datadog-api-client-rust/compare/0.9.0...v0.9.1

## 0.9.0 / 2025-03-11

### Fixed
* Remove `javascript` browser variable type by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/506
* Additional rules to inject openapi type by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/525
* Fix `ListCatalogEntity` pagination endpoint to use correct offset value by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/543
### Added
* add new related_assets filter query parameter to the get a list of metrics V2 API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/474
* Add actions and groupSignalsBy field in detection rules API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/508
* Add Workflows CRUD Public API Endpoints by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/499
* Add endpoint to retrieve Security Monitoring rule version history by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/480
* Adds override_existing_configurations and include_actively_queried_configurations to bulk tag config endpoint by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/516
* Add `number_format` to each formula in widget by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/518
* Add `trend` support for `cell_display_mode` by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/515
* Add support for span id remapper in logs pipelines processors by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/526
* Add evaluation_window and keep_alive for Security monitoring rule by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/527
* Add `extractedValuesFromScript` to multistep API tests by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/531
* Update timezone for cumulative window by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/530
* Document Agentless AWS scan options routes by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/538
* Create types for app builder queries explicitly, remove experimental flag by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/539
* Document Agentless AWS on demand routes by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/544
* Add quality_issues to monitor schema on monitor search API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/546
* Introduce public v2 endpoints for Application Security by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/532
* Add delete log index to public API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/545
* Add v2 endpoints for RUM retention filters. by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/541
* Added storage class information to the S3 archive destination by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/550
### Changed
* Revert GetSBOM to `x-unstable` by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/510
* Update documentation with account filtering info for aws_cur_config endpoints by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/521
* Update sharing APIs to match server by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/529
* Update Vulnerabilities endpoints documentation by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/533
### Deprecated
* Deprecate API management endpoints by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/520


**Full Changelog**: https://github.com/DataDog/datadog-api-client-rust/compare/0.8.0...v0.9.0

## 0.8.0 / 2025-02-05

### Fixed
* Modify owner properties to be a string by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/500
### Added
* Add UT breakdown for fargate_container_profiler billing dimension by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/432
* Add synthetics browser step public_id field by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/313
* Add support for vulnerability management  by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/433
* add start_date to suppression APIs by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/398
* Add CSM Coverage Analysis API specs by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/437
* Ephemeral Infra_host new keys in summary endpoint by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/446
* Update app builder API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/441
* Add meta and source fields to JSONAPIErrorItem by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/440
* Add CSM Agentless Read Endpoint by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/438
* Update rum doc to include new usage types by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/449
* add cost monitor type to API Spec by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/461
* Add Action Connection API for Workflow Automation by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/447
* Add `type` in Data Deletion API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/465
* Add a cost monitor example by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/469
* Add `provider_name` attribute to pipelines API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/451
* Add support for vulnerability management - GetSBOM new endpoint by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/472
* Remove preview status for GetBillingDimensionMapping endpoint by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/479
* Add encryption field to logs archive destination by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/477
* Add tags and description to logs pipelines by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/482
* Publish security notification rules API endpoints by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/475
* Publish app builder API documentation by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/453
* update public document with configuration event type by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/490
* Add support for Entity kind API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/495
* Rename `embeddedQueries` attribute to `queries` in app builder api by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/496
### Changed
* Fix specification for Azure metric filtering by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/435
* Change allow_self_lockout from string to bool by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/448
* remove flag Beta for cost-by-tag endpoint by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/487
* Added Support for Workflow Webhooks Public API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/491
* Vulnerabilities endpoints GA - Remove `x-unstable` by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/497


**Full Changelog**: https://github.com/DataDog/datadog-api-client-rust/compare/0.7.0...v0.8.0

## 0.7.0 / 2024-12-17

### Fixed
* Fix example primitive oneOf variants getting option wrapped by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/427
### Added
* Adds accepted reasons for archiving signal by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/292
* Add usage type breakdown for error tracking billing dimension by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/368
* Add Historical Job endpoints to Datadog API spec by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/367
* Add new keys for CWS Fargate Task in summary usage and usage attribution endpoints by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/371
* Add missing measures for SLOs data source by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/372
* Create AWS Integrations v2 API spec by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/129
* Add step_functions as valid enum for v1 AWS tag filter spec by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/378
* Fix authz scope descriptions by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/388
* Updated OpenAPI logs_pattern_query to support Patterns for any attribute by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/387
* Add API specification for events intake v2 by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/334
* Data Deletion Endpoints Documentation by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/374
* Add `exitIfSucceed` to multistep API tests by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/413
* Security Monitoring Rule - Add the updatedAt field in the SecurityMonitoringStandardRuleResponse by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/390
* add docs for pagination in /api/v2/metrics endpoint by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/416
* Add daily as a valid enum for SLOReportInterval by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/423
* Add new product Code Security host for summary endpoint and UA endpoints by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/392
* Add CSM Agents Read Endpoint by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/421
* Add app builder API spec by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/415
### Changed
* Fix spelling error for bindings by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/369
* Revert the earlier spelling change by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/373
* Remove mobile device ids and make all device ids simple string by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/384
* Remove support for `namespace_filters.include/exclude_all` in v2 AWS Integrations API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/386
* Add running pipelines on custom pipelines API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/381
### Removed
* Remove unnecessary field in list stream column config by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/424
### Deprecated
* Remove `/api/v2/cost/enabled` by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/410

## New Contributors
* @bthuilot made their first contribution in https://github.com/DataDog/datadog-api-client-rust/pull/419

**Full Changelog**: https://github.com/DataDog/datadog-api-client-rust/compare/0.6.0...v0.7.0

## 0.6.0 / 2024-11-07

### Fixed
* Fix Toplist widget's stacked display style - remove legend as required field by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/314
* Remove user fields that are unsupported by the Incidents API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/324
* Fix Synthetics batch status by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/362
### Added
* Add MSTeams integration metadata info by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/326
* Add `code_analysis_sa_committers_hwm` and `code_analysis_sca_committers_hwm` to UsageMetering by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/327
* Update GCP API Spec to support `is_resource_change_collection_enabled` by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/330
* Add vulnerability type to Findings API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/329
* Update Documentation for Data Stream Monitoring by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/336
* Add LLM Observability to ListStreamSource by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/335
* Add synthetics stepDetail.allowFailure and stepDetail.failure by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/344
* Integrate incident types into Incidents API documentation by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/328
* Add `use_recommended_keywords` attribute to sensitive data scanner rule spec by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/354
* Add domain allowlist endpoints by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/351
* Add v2 endpoints for RUM custom metrics. by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/350
* Documentation for beta /v2/usage/billing_dimension_mapping by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/282
* Add `alwaysExecute` and `exitIfSucceed` to Synthetics steps by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/363
* Add metric_namespace_configs to GCP v2 API by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/365
### Changed
* Edit Naming for v2 Microsoft Teams Integration Endpoints by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/325
* Change the mobile device ids from enum to string by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/323
* Mark Cost Attribution end_month parameter as not required by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/310
* Allow for any type for additionalProperties in HTTPLogItem by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/343
* Make some amendments to the new mobiles schema by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/342
* Make value be oneOf number or string by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/355
* Add examples for resources for Cloudflare by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/349
### Removed
* Remove deprecated estimated usage types for usage attribution by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/347
### Deprecated
* Deprecate two sds metadata fields by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/341
* Delete `api/v2/cost/aws_related_accounts` from spec by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/356
* Deprecate `api/v2/cost/enabled` by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/358


**Full Changelog**: https://github.com/DataDog/datadog-api-client-rust/compare/0.5.0...v0.6.0

## 0.5.0 / 2024-10-02

### Fixed
* change schema used in FastlyServicesResponse by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/304
### Added
* Add new synthetics HTTP javascript assertion by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/229
* Dashboards - Toplist widget style - Add palette by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/278
* Allow Table Widget requests to specify text replace formatting in dashboards by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/279
* Add documentation for Data Jobs Monitoring summary keys by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/284
* Update estimate docs with realtime changes by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/308
* Ensure clients can handle empty oneOf objects by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/305
* Add referenceTables field to security monitoring endpoints by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/301
* Add UA documentation for new DJM usage_type by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/302
* Add v2 endpoints for MS Teams Integration by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/311
* Add documention for OCI Integration by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/317
* Add schema for mobile test by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/293
* Add Synthetics endpoint to fetch uptimes in API spec by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/272
### Changed
* Split the synthetics request port field into a oneOf by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/289
* Remove unused field `color` in `TeamUpdateAttributes` by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/285
* Powerpack add support for prefix and available values by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/294
* Support DD_SITE env var and document server variable usage by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/306
* Update v2 metrics list endpoint filter by metric type to use metric type category by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/309


**Full Changelog**: https://github.com/DataDog/datadog-api-client-rust/compare/0.4.0...v0.5.0

## 0.4.0 / 2024-09-04

### Fixed
* Add `is_totp` and `is_fido` to Synthetic global variables by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/197
### Added
* Add `api_key` and `name` to `CloudflareAccountResponseAttributes`. by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/241
* Add `api_key` and `name` to `FastlyAccountUpdateRequestAttributes`. by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/242
* Add `opsgenie_api_key` to `OpsgenieServiceResponseAttributes`. by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/243
* Add `category` and `remote_config_read_enabled` to `APIKeyCreateAttributes`, and add `LeakedKey`. by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/244
* Allow 4 group-bys for pattern viz by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/250
* add url attribute to metrics assets v2 api by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/252
* Add editable field to suppression rule by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/161
* Handle nested oneOf models by @skarimo in https://github.com/DataDog/datadog-api-client-rust/pull/259
* Add `num_flex_logs_retention_days` field to logs_indexes api spec by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/253
* Software catalog openapi spec by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/260
### Changed
* include additionalProperties by default and check when false by @amaskara-dd in https://github.com/DataDog/datadog-api-client-rust/pull/249
* allow variables in port by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/236
* Fix VFTs and extracted local variables enum types by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/218
* Changed Widget time schema to add support for new fixed_span and live_span object by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/239
### Deprecated
* mark groupby_simple_monitor as deprecated by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/269


**Full Changelog**: https://github.com/DataDog/datadog-api-client-rust/compare/0.3.0...v0.4.0

## 0.3.0 / 2024-08-12

### Added
* Documentation for new device tags endpoints by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/213
* Update documentation for Flex Logs Starter by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/227
### Changed
* add mfa_enabled field and change created_at type to datetime by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/228


**Full Changelog**: https://github.com/DataDog/datadog-api-client-rust/compare/0.2.0...v0.3.0

## 0.2.0 / 2024-08-01

### Fixed
* fix monitor enum by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/183
* dashboards add support for time-slice SLOs by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/184
* Make modified by field nullable for get all API keys by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/189
* Add `409 Conflict` to `CreateGlobalVariable` by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/201
### Added
* add cross org uuids to timeseries query by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/149
* Add network performance monitor type to API spec by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/162
* Document `force_delete_dependencies` for synthetics test deletion by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/153
* Support metric filtering in integration azure GET, PUT APIs by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/167
* add enableProfiling and enableSecurityTesting options by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/176
* Add convert rule JSON to terraform to Datadog API Spec. by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/151
* add changes for datadog partner program to estimated cost and billable usage APIs by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/155
* Add type as a required field for the different basic auth types by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/169
* Adding Network Device Monitoring API Documentation by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/164
* Security Monitoring - Support anomaly threshold detection method by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/181
* update hourly usage API docs for partner program by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/190
* Add resource_type query param to authn mapping spec by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/128
* Add rum stream to API definition by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/196
* Support `incident_analytics` enum in dashboard widget `FormulaAndFunctionEventsDataSource` data sources by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/208
* update usage summary API docs for partner program by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/205
* update historical_cost and projected_cost for partner program by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/194
* Add custom cost endpoints to public API documentation by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/209
* Update documentation for Cloud SIEM Analyzed Logs by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/211
* Update documentation for App Sec SCA by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/199
* Add trigger API documentation for workflow automation by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/204
* Add PUT endpoint to scorecards APIs by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/219
### Changed
* Rename examples with OperationIDs by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/192
### Deprecated
* Deprecate `ListAWSRelatedAccounts` by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/200

## New Contributors
* @amaskara-dd made their first contribution in https://github.com/DataDog/datadog-api-client-rust/pull/188

**Full Changelog**: https://github.com/DataDog/datadog-api-client-rust/compare/0.1.3...v0.2.0

## 0.1.3 / 2024-07-01

### Fixed
* Security Monitoring - Define specific payload for rule validation/testing by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/126
* Remove the maximum limitation for the synthetics renotify_interval monitor option by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/130
* Add bodyHash as a synthetics assertion type. by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/131
* Add missing attributes envelope in ListAPIs response by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/140
### Added
* Allow the usage of the filters field when creating an agent rule by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/106
* Add tileDef sort attribute by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/108
* Add Security Monitoring rule test endpoint by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/122
* Add originalFileName field to the SyntheticsTestRequestBodyFile definition by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/127
* Add support for API management ListAPIs by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/134
* Add elementsOperator to json path assertion for synthetic HTTP tests by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/146
* Add /api/v2/org_configs specs by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/145
* Support rustls with feature flag via reqwest by @skeggse in https://github.com/DataDog/datadog-api-client-rust/pull/158
* Update docs for RU Rollout New and Deprecated Keys planned for Oct 1st by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/160
* Add option for wait step in multistep api tests by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/159
### Changed
* Monitor priority can have custom ranges and be null by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/154

## New Contributors
* @jack-edmonds-dd made their first contribution in https://github.com/DataDog/datadog-api-client-rust/pull/150
* @skeggse made their first contribution in https://github.com/DataDog/datadog-api-client-rust/pull/158

**Full Changelog**: https://github.com/DataDog/datadog-api-client-rust/compare/0.0.3...v0.1.3

## 0.0.3 / 2024-05-22

### Fixed
* Fix incorrect propagation of nullable rendering within additionalProperties by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/96
### Added
* Add support variablesFromScript in Synthetics API test by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/83
* Add JSONSchema assertion support to API and multistep tests by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/52
* add 1 day logs to usage api docs by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/90
* Update UserTeamIncluded to include teams by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/95
* Security Monitoring - Make Default Tags available in the response by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/105
* Add flex logs storage tier by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/107
### Changed
* Rename the Cloud Workload Security tag to CSM Threats by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/94
* Update license after code generation by @HantingZhang2 in https://github.com/DataDog/datadog-api-client-rust/pull/110


**Full Changelog**: https://github.com/DataDog/datadog-api-client-rust/compare/0.0.2...v0.0.3

## 0.0.2 / 2024-04-16

### Fixed
* Build form data request body manually by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/63
* fix case search documentation by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/80
### Added
* Add UA documentation for online_archive and incident_management by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/62
* Mark `unit` as nullable by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/65
* Add query_interval_seconds to time-slice SLO condition parameters by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/68
* Support providing files for the file upload feature when creating a Synthetic API test by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/67
* Documentation upgrades by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/66
* Adding SLO Reporting API Documentation by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/50
* Security Monitoring Suppression - Add data_exclusion_query field by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/73
* aws api adding extended and deprecating old resource collection field by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/71
### Changed
* Add Team relationship to AuthNMappings by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/60
* Refactor imports by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/69
* Handle datetime format by @HantingZhang2 in https://github.com/DataDog/datadog-api-client-rust/pull/41
* Add UUID support by @HantingZhang2 in https://github.com/DataDog/datadog-api-client-rust/pull/47
* Replace duplicate error enums with a single variant per schema by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/77

**Full Changelog**: https://github.com/DataDog/datadog-api-client-rust/commits/v0.0.2

## 0.0.1 / 2024-03-28

### Fixed
* Always serialize required nullable fields by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/16
* Fix edge case naming by @skarimo in https://github.com/DataDog/datadog-api-client-rust/pull/18
* Update license check script and actions CI by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/32
* Custom de/serializing handling for enums by @skarimo in https://github.com/DataDog/datadog-api-client-rust/pull/31
* Optimize example generation by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/40
### Added
* Add all APIs without oneOfs by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/5
* Add support for `unstableOperations` by @skarimo in https://github.com/DataDog/datadog-api-client-rust/pull/12
* Add `unparsedObject` support by @skarimo in https://github.com/DataDog/datadog-api-client-rust/pull/33
* Remove deprecated warnings by @skarimo in https://github.com/DataDog/datadog-api-client-rust/pull/34
* Add proxy support by @HantingZhang2 in https://github.com/DataDog/datadog-api-client-rust/pull/39
* Add validation endpoint for Security Monitoring Rules by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/58
* Add retry by @HantingZhang2 in https://github.com/DataDog/datadog-api-client-rust/pull/42
### Changed
* Introduce API instance pattern by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/3
* Add cassette record/replay/passthrough modes in bdd runner by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/4
* Implement OneOfs and remove default on enums by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/6
* Bugfixes based on BDD testing by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/7
* Add builder-like pattern to API instances and models by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/9
* End user usability refactors by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/11
* Configurable server variables by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/15
* Remove Option wrapper in successful responses by @skarimo in https://github.com/DataDog/datadog-api-client-rust/pull/20
* Remove `x-generate-alias-as-model` support by @skarimo in https://github.com/DataDog/datadog-api-client-rust/pull/25
* Example generation by @nkzou in https://github.com/DataDog/datadog-api-client-rust/pull/27
### Deprecated
* Remove deprecated /api/v1/usage/attribution by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/45
* Deprecate legacy hourly usage metering endpoints by @api-clients-generation-pipeline in https://github.com/DataDog/datadog-api-client-rust/pull/53

## New Contributors
* @nkzou made their first contribution in https://github.com/DataDog/datadog-api-client-rust/pull/1
* @skarimo made their first contribution in https://github.com/DataDog/datadog-api-client-rust/pull/13
* @HantingZhang2 made their first contribution in https://github.com/DataDog/datadog-api-client-rust/pull/17
* @antonio-ramadas-dd made their first contribution in https://github.com/DataDog/datadog-api-client-rust/pull/37
* @api-clients-generation-pipeline made their first contribution in https://github.com/DataDog/datadog-api-client-rust/pull/38

**Full Changelog**: https://github.com/DataDog/datadog-api-client-rust/commits/2b9c33b
