# PrometheusMetric

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** |  | 
**description** | Option<**String**> |  | [optional]
**attributes** | Option<**std::collections::HashMap<String, String>**> |  | [optional]
**interval_start_ts_nanos** | Option<**i64**> |  | [optional]
**interval_end_ts_nanos** | **i64** |  | 
**value** | **f64** |  | 
**unit** | **String** |  | 
**kind** | **Kind** |  (enum: gauge, counter, histogram, summary, info, state_set, unknown) | 
**trace_id** | Option<**String**> |  | [optional]
**span_id** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


