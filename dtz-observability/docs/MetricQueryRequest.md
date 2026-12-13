# MetricQueryRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** | name of the metric | 
**start** | [**chrono::DateTime<chrono::FixedOffset>**](chrono::DateTime<chrono::FixedOffset>.md) | rows whose interval ended at or after this moment | 
**end** | [**chrono::DateTime<chrono::FixedOffset>**](chrono::DateTime<chrono::FixedOffset>.md) | and before this moment; at most 31 days after `start` | 
**attributes** | Option<**std::collections::HashMap<String, String>**> | attributes a row has to carry with exactly these values | [optional]
**limit** | Option<**i32**> | rows per page | [optional][default to 1000]
**after** | Option<**String**> | the `next` of the page before | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


