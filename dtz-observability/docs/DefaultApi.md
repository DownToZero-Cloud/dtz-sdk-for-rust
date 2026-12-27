# \DefaultApi

All URIs are relative to *https://observability.dtz.rocks/api/2021-12-21*

Method | HTTP request | Description
------------- | ------------- | -------------
[**admin_clean_tombstones**](DefaultApi.md#admin_clean_tombstones) | **POST** /prometheus/api/v1/admin/tsdb/clean_tombstones | clean tombstones (disabled: no tombstones)
[**admin_delete_series**](DefaultApi.md#admin_delete_series) | **POST** /prometheus/api/v1/admin/tsdb/delete_series | delete series (disabled: DTZ deletes nothing by request)
[**admin_snapshot**](DefaultApi.md#admin_snapshot) | **POST** /prometheus/api/v1/admin/tsdb/snapshot | snapshot TSDB (disabled: no TSDB blocks)
[**disable**](DefaultApi.md#disable) | **POST** /disable | disable the observability service
[**enable**](DefaultApi.md#enable) | **POST** /enable | enable the observability service
[**get_alerts**](DefaultApi.md#get_alerts) | **GET** /prometheus/api/v1/alerts | active alerts (DTZ has no alerting engine)
[**get_build_info**](DefaultApi.md#get_build_info) | **GET** /prometheus/api/v1/status/buildinfo | retreive build information about the dtz backend
[**get_log_activity**](DefaultApi.md#get_log_activity) | **GET** /log/activity | get log activity over time
[**get_log_attributes**](DefaultApi.md#get_log_attributes) | **GET** /log/attribute | get log attributes
[**get_logs**](DefaultApi.md#get_logs) | **GET** /log | get logs
[**get_metric_metadata**](DefaultApi.md#get_metric_metadata) | **GET** /prometheus/api/v1/metadata | query metric metadata
[**get_query_exemplars**](DefaultApi.md#get_query_exemplars) | **GET** /prometheus/api/v1/query_exemplars | exemplars (discarded at ingest, always empty)
[**get_rules**](DefaultApi.md#get_rules) | **GET** /prometheus/api/v1/rules | recording and alerting rules (DTZ has none)
[**get_stats**](DefaultApi.md#get_stats) | **GET** /stats | get statistics
[**get_status_config**](DefaultApi.md#get_status_config) | **GET** /prometheus/api/v1/status/config | server configuration (none)
[**get_status_flags**](DefaultApi.md#get_status_flags) | **GET** /prometheus/api/v1/status/flags | server flags (none; configuration is environment)
[**get_status_runtimeinfo**](DefaultApi.md#get_status_runtimeinfo) | **GET** /prometheus/api/v1/status/runtimeinfo | runtime information of the service
[**get_status_tsdb**](DefaultApi.md#get_status_tsdb) | **GET** /prometheus/api/v1/status/tsdb | series statistics of the last day of the caller's context
[**get_status_walreplay**](DefaultApi.md#get_status_walreplay) | **GET** /prometheus/api/v1/status/walreplay | WAL replay status (no WAL)
[**get_targets**](DefaultApi.md#get_targets) | **GET** /prometheus/api/v1/targets | scrape targets (DTZ ingests pushes, none exist)
[**get_targets_metadata**](DefaultApi.md#get_targets_metadata) | **GET** /prometheus/api/v1/targets/metadata | target metadata (DTZ has no scrape targets)
[**list_label_values**](DefaultApi.md#list_label_values) | **GET** /prometheus/api/v1/label/{label}/values | list all available values for one labels
[**list_labels**](DefaultApi.md#list_labels) | **GET** /prometheus/api/v1/labels | list all available labels
[**list_series**](DefaultApi.md#list_series) | **GET** /prometheus/api/v1/series | the label sets of the series matching match[] in a time range
[**list_series_post**](DefaultApi.md#list_series_post) | **POST** /prometheus/api/v1/series | the label sets of the series matching match[] in a time range (form)
[**post_log**](DefaultApi.md#post_log) | **POST** /log/push | push log data
[**post_metric**](DefaultApi.md#post_metric) | **POST** /metric | push metric data
[**post_prometheus**](DefaultApi.md#post_prometheus) | **POST** /prometheus | Push endpoint for prometheus data.
[**post_prometheus_metric**](DefaultApi.md#post_prometheus_metric) | **POST** /2026-12-25/metric | push metric data (Prometheus model)
[**post_write**](DefaultApi.md#post_write) | **POST** /prometheus/api/v1/write | remote write (protobuf)
[**query_log_activity**](DefaultApi.md#query_log_activity) | **POST** /log/activity | get log activity over time filtered
[**query_logs**](DefaultApi.md#query_logs) | **POST** /log | query logs
[**query_metrics**](DefaultApi.md#query_metrics) | **POST** /metric/query | read the stored rows of one metric
[**query_prometheus**](DefaultApi.md#query_prometheus) | **GET** /prometheus/api/v1/query | instant PromQL query
[**query_prometheus_metrics**](DefaultApi.md#query_prometheus_metrics) | **POST** /2026-12-25/metric/query | read the stored rows of one metric (Prometheus model)
[**query_prometheus_post**](DefaultApi.md#query_prometheus_post) | **POST** /prometheus/api/v1/query | instant PromQL query (form)
[**query_range_prometheus**](DefaultApi.md#query_range_prometheus) | **GET** /prometheus/api/v1/query_range | range PromQL query
[**query_range_prometheus_post**](DefaultApi.md#query_range_prometheus_post) | **POST** /prometheus/api/v1/query_range | range PromQL query (form)



## admin_clean_tombstones

> admin_clean_tombstones()
clean tombstones (disabled: no tombstones)

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_delete_series

> admin_delete_series()
delete series (disabled: DTZ deletes nothing by request)

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_snapshot

> admin_snapshot()
snapshot TSDB (disabled: no TSDB blocks)

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## disable

> disable()
disable the observability service

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## enable

> enable()
enable the observability service

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_alerts

> serde_json::Value get_alerts()
active alerts (DTZ has no alerting engine)

### Parameters

This endpoint does not need any parameter.

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_build_info

> models::GetBuildInfo200Response get_build_info()
retreive build information about the dtz backend

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetBuildInfo200Response**](getBuildInfo_200_response.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: text/plain

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_log_activity

> Vec<models::GetLogActivity200ResponseInner> get_log_activity()
get log activity over time

### Parameters

This endpoint does not need any parameter.

### Return type

[**Vec<models::GetLogActivity200ResponseInner>**](getLogActivity_200_response_inner.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_log_attributes

> Vec<models::GetLogAttributes200ResponseInner> get_log_attributes()
get log attributes

### Parameters

This endpoint does not need any parameter.

### Return type

[**Vec<models::GetLogAttributes200ResponseInner>**](getLogAttributes_200_response_inner.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_logs

> Vec<models::DtzLogsInner> get_logs()
get logs

### Parameters

This endpoint does not need any parameter.

### Return type

[**Vec<models::DtzLogsInner>**](DtzLogs_inner.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_metric_metadata

> models::GetMetricMetadata200Response get_metric_metadata(metric, limit, limit_per_metric)
query metric metadata

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**metric** | Option<**String**> | only this metric |  |
**limit** | Option<**i32**> | the most metrics to return |  |
**limit_per_metric** | Option<**i32**> | the most entries per metric |  |

### Return type

[**models::GetMetricMetadata200Response**](getMetricMetadata_200_response.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: text/plain

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_query_exemplars

> serde_json::Value get_query_exemplars()
exemplars (discarded at ingest, always empty)

### Parameters

This endpoint does not need any parameter.

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_rules

> serde_json::Value get_rules()
recording and alerting rules (DTZ has none)

### Parameters

This endpoint does not need any parameter.

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_stats

> models::GetStats200Response get_stats()
get statistics

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetStats200Response**](getStats_200_response.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_status_config

> serde_json::Value get_status_config()
server configuration (none)

### Parameters

This endpoint does not need any parameter.

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_status_flags

> serde_json::Value get_status_flags()
server flags (none; configuration is environment)

### Parameters

This endpoint does not need any parameter.

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_status_runtimeinfo

> serde_json::Value get_status_runtimeinfo()
runtime information of the service

### Parameters

This endpoint does not need any parameter.

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_status_tsdb

> serde_json::Value get_status_tsdb(limit)
series statistics of the last day of the caller's context

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**limit** | Option<**i32**> | entries per statistic, 1 to 10000, 10 when absent |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_status_walreplay

> serde_json::Value get_status_walreplay()
WAL replay status (no WAL)

### Parameters

This endpoint does not need any parameter.

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_targets

> serde_json::Value get_targets()
scrape targets (DTZ ingests pushes, none exist)

### Parameters

This endpoint does not need any parameter.

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_targets_metadata

> serde_json::Value get_targets_metadata()
target metadata (DTZ has no scrape targets)

### Parameters

This endpoint does not need any parameter.

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_label_values

> models::ListLabelValues200Response list_label_values(label, match_left_square_bracket_right_square_bracket, start, end, limit)
list all available values for one labels

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**label** | **String** | name of the label | [required] |
**match_left_square_bracket_right_square_bracket** | Option<**String**> | series selector |  |
**start** | Option<**String**> | seconds since the epoch or RFC 3339; a day before end when absent |  |
**end** | Option<**String**> | seconds since the epoch or RFC 3339; defaults to now |  |
**limit** | Option<**i32**> | the most results to return; 0 or none for all |  |

### Return type

[**models::ListLabelValues200Response**](listLabelValues_200_response.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: text/plain

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_labels

> models::ListLabelValues200Response list_labels(match_left_square_bracket_right_square_bracket, start, end, limit)
list all available labels

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**match_left_square_bracket_right_square_bracket** | Option<**String**> | series selector |  |
**start** | Option<**String**> | seconds since the epoch or RFC 3339; a day before end when absent |  |
**end** | Option<**String**> | seconds since the epoch or RFC 3339; defaults to now |  |
**limit** | Option<**i32**> | the most results to return; 0 or none for all |  |

### Return type

[**models::ListLabelValues200Response**](listLabelValues_200_response.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: text/plain

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_series

> serde_json::Value list_series(match_left_square_bracket_right_square_bracket, start, end, limit)
the label sets of the series matching match[] in a time range

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**match_left_square_bracket_right_square_bracket** | Option<**String**> |  |  |
**start** | Option<**String**> |  |  |
**end** | Option<**String**> |  |  |
**limit** | Option<**i32**> | the most results to return; 0 or none for all |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_series_post

> serde_json::Value list_series_post(match_left_square_bracket_right_square_bracket, start, end, limit)
the label sets of the series matching match[] in a time range (form)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**match_left_square_bracket_right_square_bracket** | Option<**String**> |  |  |
**start** | Option<**String**> |  |  |
**end** | Option<**String**> |  |  |
**limit** | Option<**i32**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## post_log

> post_log(post_log_request_inner)
push log data

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**post_log_request_inner** | Option<[**Vec<models::PostLogRequestInner>**](postLog_request_inner.md)> | log data |  |

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## post_metric

> post_metric(dtz_metric)
push metric data

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**dtz_metric** | Option<[**Vec<models::DtzMetric>**](DtzMetric.md)> | metric data |  |

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## post_prometheus

> post_prometheus(body)
Push endpoint for prometheus data.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**body** | Option<**String**> | prometheus format |  |

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: text/plain
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## post_prometheus_metric

> post_prometheus_metric(prometheus_metric)
push metric data (Prometheus model)

The 2026-12-25 model, side by side with /metric. Same shape as DtzMetric, but `kind` is a Prometheus metric type.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**prometheus_metric** | Option<[**Vec<models::PrometheusMetric>**](PrometheusMetric.md)> | metric data |  |

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## post_write

> post_write(body, content_encoding)
remote write (protobuf)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**body** | **std::path::PathBuf** |  | [required] |
**content_encoding** | Option<**String**> | snappy for a compressed body, absent for a plain one |  |

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: application/x-protobuf
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## query_log_activity

> Vec<models::GetLogActivity200ResponseInner> query_log_activity(query_logs_request)
get log activity over time filtered

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**query_logs_request** | Option<[**QueryLogsRequest**](QueryLogsRequest.md)> | log query |  |

### Return type

[**Vec<models::GetLogActivity200ResponseInner>**](getLogActivity_200_response_inner.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## query_logs

> Vec<models::DtzLogsInner> query_logs(query_logs_request)
query logs

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**query_logs_request** | Option<[**QueryLogsRequest**](QueryLogsRequest.md)> | log query |  |

### Return type

[**Vec<models::DtzLogsInner>**](DtzLogs_inner.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## query_metrics

> models::MetricQueryResponse query_metrics(metric_query_request)
read the stored rows of one metric

Returns the rows of one metric of the caller's context whose interval ended in the given time range, oldest first, as they were posted. A page holds at most `limit` rows; `next` of the answer is handed back as `after` for the following page.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**metric_query_request** | [**MetricQueryRequest**](MetricQueryRequest.md) | metric query | [required] |

### Return type

[**models::MetricQueryResponse**](MetricQueryResponse.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## query_prometheus

> serde_json::Value query_prometheus(query, time, timeout, limit, stats)
instant PromQL query

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**query** | **String** |  | [required] |
**time** | Option<**String**> | seconds since the epoch, fractional, or RFC 3339; defaults to now |  |
**timeout** | Option<**String**> |  |  |
**limit** | Option<**i32**> | the most results to return; 0 or none for all |  |
**stats** | Option<**String**> | true or all adds query statistics |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## query_prometheus_metrics

> models::PrometheusMetricQueryResponse query_prometheus_metrics(metric_query_request)
read the stored rows of one metric (Prometheus model)

The 2026-12-25 counterpart of /metric/query: same request and paging, Prometheus type names as `kind`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**metric_query_request** | [**MetricQueryRequest**](MetricQueryRequest.md) | metric query | [required] |

### Return type

[**models::PrometheusMetricQueryResponse**](PrometheusMetricQueryResponse.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## query_prometheus_post

> serde_json::Value query_prometheus_post(query, time, timeout, limit, stats)
instant PromQL query (form)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**query** | Option<**String**> |  |  |
**time** | Option<**String**> |  |  |
**timeout** | Option<**String**> |  |  |
**limit** | Option<**i32**> |  |  |
**stats** | Option<**String**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## query_range_prometheus

> serde_json::Value query_range_prometheus(query, start, end, step, timeout, limit, stats)
range PromQL query

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**query** | **String** |  | [required] |
**start** | **String** |  | [required] |
**end** | **String** |  | [required] |
**step** | **String** | a duration such as 15s, or a number of seconds | [required] |
**timeout** | Option<**String**> |  |  |
**limit** | Option<**i32**> | the most results to return; 0 or none for all |  |
**stats** | Option<**String**> | true or all adds query statistics |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## query_range_prometheus_post

> serde_json::Value query_range_prometheus_post(query, start, end, step, timeout, limit, stats)
range PromQL query (form)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**query** | Option<**String**> |  |  |
**start** | Option<**String**> |  |  |
**end** | Option<**String**> |  |  |
**step** | Option<**String**> |  |  |
**timeout** | Option<**String**> |  |  |
**limit** | Option<**i32**> |  |  |
**stats** | Option<**String**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

