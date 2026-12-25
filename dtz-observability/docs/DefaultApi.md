# \DefaultApi

All URIs are relative to *https://observability.dtz.rocks/api/2021-12-21*

Method | HTTP request | Description
------------- | ------------- | -------------
[**disable**](DefaultApi.md#disable) | **POST** /disable | disable the observability service
[**enable**](DefaultApi.md#enable) | **POST** /enable | enable the observability service
[**get_build_info**](DefaultApi.md#get_build_info) | **GET** /prometheus/api/v1/status/buildinfo | retreive build information about the dtz backend
[**get_log_activity**](DefaultApi.md#get_log_activity) | **GET** /log/activity | get log activity over time
[**get_log_attributes**](DefaultApi.md#get_log_attributes) | **GET** /log/attribute | get log attributes
[**get_logs**](DefaultApi.md#get_logs) | **GET** /log | get logs
[**get_metric_metadata**](DefaultApi.md#get_metric_metadata) | **GET** /prometheus/api/v1/metadata | query metric metadata
[**get_stats**](DefaultApi.md#get_stats) | **GET** /stats | get statistics
[**list_label_values**](DefaultApi.md#list_label_values) | **GET** /prometheus/api/v1/label/{label}/values | list all available values for one labels
[**list_labels**](DefaultApi.md#list_labels) | **GET** /prometheus/api/v1/labels | list all available labels
[**list_series**](DefaultApi.md#list_series) | **GET** /prometheus/api/v1/series | the label sets of the series matching match[] in a time range
[**list_series_post**](DefaultApi.md#list_series_post) | **POST** /prometheus/api/v1/series | the label sets of the series matching match[] in a time range (form)
[**post_log**](DefaultApi.md#post_log) | **POST** /log/push | push log data
[**post_metric**](DefaultApi.md#post_metric) | **POST** /metric | push metric data
[**post_prometheus**](DefaultApi.md#post_prometheus) | **POST** /prometheus | Push endpoint for prometheus data.
[**query_log_activity**](DefaultApi.md#query_log_activity) | **POST** /log/activity | get log activity over time filtered
[**query_logs**](DefaultApi.md#query_logs) | **POST** /log | query logs
[**query_metrics**](DefaultApi.md#query_metrics) | **POST** /metric/query | read the stored rows of one metric
[**query_prometheus**](DefaultApi.md#query_prometheus) | **GET** /prometheus/api/v1/query | instant PromQL query
[**query_prometheus_post**](DefaultApi.md#query_prometheus_post) | **POST** /prometheus/api/v1/query | instant PromQL query (form)
[**query_range_prometheus**](DefaultApi.md#query_range_prometheus) | **GET** /prometheus/api/v1/query_range | range PromQL query
[**query_range_prometheus_post**](DefaultApi.md#query_range_prometheus_post) | **POST** /prometheus/api/v1/query_range | range PromQL query (form)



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

> models::GetMetricMetadata200Response get_metric_metadata()
query metric metadata

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetMetricMetadata200Response**](getMetricMetadata_200_response.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: text/plain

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


## list_label_values

> models::ListLabelValues200Response list_label_values(label)
list all available values for one labels

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**label** | **String** | name of the label | [required] |

### Return type

[**models::ListLabelValues200Response**](listLabelValues_200_response.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: text/plain

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_labels

> models::ListLabelValues200Response list_labels()
list all available labels

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::ListLabelValues200Response**](listLabelValues_200_response.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: text/plain

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_series

> serde_json::Value list_series(match_left_square_bracket_right_square_bracket, start, end)
the label sets of the series matching match[] in a time range

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**match_left_square_bracket_right_square_bracket** | Option<**String**> |  |  |
**start** | Option<**String**> |  |  |
**end** | Option<**String**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_series_post

> serde_json::Value list_series_post(match_left_square_bracket_right_square_bracket, start, end)
the label sets of the series matching match[] in a time range (form)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**match_left_square_bracket_right_square_bracket** | Option<**String**> |  |  |
**start** | Option<**String**> |  |  |
**end** | Option<**String**> |  |  |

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

> serde_json::Value query_prometheus(query, time, timeout)
instant PromQL query

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**query** | **String** |  | [required] |
**time** | Option<**String**> | seconds since the epoch, fractional, or RFC 3339; defaults to now |  |
**timeout** | Option<**String**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## query_prometheus_post

> serde_json::Value query_prometheus_post(query, time, timeout)
instant PromQL query (form)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**query** | Option<**String**> |  |  |
**time** | Option<**String**> |  |  |
**timeout** | Option<**String**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## query_range_prometheus

> serde_json::Value query_range_prometheus(query, start, end, step, timeout)
range PromQL query

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**query** | **String** |  | [required] |
**start** | **String** |  | [required] |
**end** | **String** |  | [required] |
**step** | **String** | a duration such as 15s, or a number of seconds | [required] |
**timeout** | Option<**String**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## query_range_prometheus_post

> serde_json::Value query_range_prometheus_post(query, start, end, step, timeout)
range PromQL query (form)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**query** | Option<**String**> |  |  |
**start** | Option<**String**> |  |  |
**end** | Option<**String**> |  |  |
**step** | Option<**String**> |  |  |
**timeout** | Option<**String**> |  |  |

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

