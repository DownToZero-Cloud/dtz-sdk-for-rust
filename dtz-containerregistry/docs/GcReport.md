# GcReport

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**namespace** | Option<**String**> |  | [optional]
**dry_run** | Option<**bool**> |  | [optional]
**uploads_deleted** | Option<**i64**> |  | [optional]
**marked** | Option<**i64**> | digests found unreachable in this run | [optional]
**swept** | Option<**i64**> | digests deleted after thirty days unreachable | [optional]
**metadata_objects_deleted** | Option<**i64**> |  | [optional]
**bytes_reclaimed** | Option<**i64**> |  | [optional]
**integrity_issues** | Option<**i64**> | pointers and manifests that could not be read; nothing is deleted on their account | [optional]
**errors** | Option<**Vec<String>**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


