# CreateJobRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** |  | 
**container_image** | **String** |  | 
**container_pull_user** | Option<**String**> |  | [optional]
**container_pull_pwd** | Option<**String**> |  | [optional]
**schedule_type** | **ScheduleType** |  (enum: relaxed, precise, none) | 
**schedule_cron** | Option<**String**> |  | [optional]
**schedule_repeat** | Option<**String**> | ecoMode repetition bounds in the format 'min(<freq>) max(<freq>)'. Allowed frequencies: hourly, daily, weekly, monthly. See docs/scheduling.md. | [optional]
**env_variables** | Option<[**std::collections::HashMap<String, models::CreateJobRequestEnvVariablesValue>**](CreateJobRequestEnvVariablesValue.md)> |  | [optional]
**mounts** | Option<[**Vec<models::VolumeMount>**](VolumeMount.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


