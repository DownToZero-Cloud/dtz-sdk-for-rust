# \DefaultApi

All URIs are relative to *https://objectstore.dtz.rocks/api/2022-11-28*

Method | HTTP request | Description
------------- | ------------- | -------------
[**delete_object**](DefaultApi.md#delete_object) | **DELETE** /obj/{objectPath} | Delete object
[**disable_service**](DefaultApi.md#disable_service) | **POST** /disable | disable the objectstore service, this operation removes all users from the storage and also deletes all content stored in the objectstore
[**enable_service**](DefaultApi.md#enable_service) | **POST** /enable | enable the objectstore service
[**get_object**](DefaultApi.md#get_object) | **GET** /obj/{objectPath} | Get Object
[**get_object_metadata**](DefaultApi.md#get_object_metadata) | **HEAD** /obj/{objectPath} | Get Object Metadata
[**list_objects**](DefaultApi.md#list_objects) | **GET** /obj/ | List objects
[**put_object**](DefaultApi.md#put_object) | **PUT** /obj/{objectPath} | Put Object
[**stats**](DefaultApi.md#stats) | **GET** /stats | get service statistics



## delete_object

> delete_object(object_path, x_dtz_realm, if_match)
Delete object

This can only be done by the logged in user.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**object_path** | **String** | object path (may include slashes; treated as catch-all) | [required] |
**x_dtz_realm** | Option<**String**> | see docs https://downtozero.cloud/docs e.g. dtz-objectstore |  |
**if_match** | Option<**String**> | delete only if the current ETag is one of these (comma separated), or \"*\" for any existing object |  |

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## disable_service

> disable_service()
disable the objectstore service, this operation removes all users from the storage and also deletes all content stored in the objectstore

Deletes every object of the context and then takes the role `objectstore/admin` from everybody who holds it. This cannot be undone. Data that other services keep for the context, such as volumes, is not deleted. Only an admin of the context can call it. If it answers 502 or 503, a part of the objects is left; the next call continues.

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## enable_service

> enable_service()
enable the objectstore service

Creates the role `objectstore/admin` of the context and gives it to the admins of the context. An admin of a context can use the object store of that context without this call; the role is what gives access to an identity that is not an admin of the context.

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_object

> Vec<u8> get_object(object_path, x_dtz_realm, if_match, if_none_match)
Get Object

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**object_path** | **String** | object path (may include slashes; treated as catch-all) | [required] |
**x_dtz_realm** | Option<**String**> | see docs https://downtozero.cloud/docs e.g. dtz-objectstore |  |
**if_match** | Option<**String**> |  |  |
**if_none_match** | Option<**String**> |  |  |

### Return type

[**Vec<u8>**](Vec<u8>.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: */*, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_object_metadata

> get_object_metadata(object_path, x_dtz_realm, if_match, if_none_match)
Get Object Metadata

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**object_path** | **String** | object path (may include slashes; treated as catch-all) | [required] |
**x_dtz_realm** | Option<**String**> | see docs https://downtozero.cloud/docs e.g. dtz-objectstore |  |
**if_match** | Option<**String**> |  |  |
**if_none_match** | Option<**String**> |  |  |

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_objects

> Vec<models::ObjectMetadata> list_objects(prefix, after, x_dtz_realm)
List objects

Returns at most 1000 objects, ordered by key. After a full page, the next one follows with the last returned key as `after`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**prefix** | Option<**String**> | prefix to search for |  |
**after** | Option<**String**> | return only objects whose key comes after this one; it does not have to exist |  |
**x_dtz_realm** | Option<**String**> | see docs https://downtozero.cloud/docs e.g. dtz-objectstore |  |

### Return type

[**Vec<models::ObjectMetadata>**](ObjectMetadata.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## put_object

> put_object(object_path, x_dtz_expiration, x_dtz_expire_in, x_dtz_expire_at, x_dtz_signature, if_match, if_none_match, x_dtz_realm, body)
Put Object

With If-None-Match \"*\" the object is written only if it does not exist; with If-Match only if its current ETag is listed. An expired object counts as absent. A conditional write is atomic against other conditional writes on the same object; a plain write is not ordered against them and may be overwritten by a conditional write that started before it.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**object_path** | **String** | object path (may include slashes; treated as catch-all) | [required] |
**x_dtz_expiration** | Option<**String**> | expiration of the object, format is a iso8601 duration,e.g. \"P1D\" for 1 day, \"PT2H\" for 2 hours |  |
**x_dtz_expire_in** | Option<**String**> | expiration of the object, format is a iso8601 duration,e.g. \"P1D\" for 1 day, \"PT2H\" for 2 hours |  |
**x_dtz_expire_at** | Option<**jiff::Timestamp**> | expiration of the object, format is a rfc3339 timestamp, e.g. \"2025-04-01T13:44:00Z\" |  |
**x_dtz_signature** | Option<**String**> | base64 of a 64 byte ed25519 signature made by the uploader, stored with the object and returned on every read |  |
**if_match** | Option<**String**> | write only if the current ETag is one of these (comma separated), or \"*\" for any existing object |  |
**if_none_match** | Option<**String**> | only \"*\", write only if the object does not exist |  |
**x_dtz_realm** | Option<**String**> | see docs https://downtozero.cloud/docs e.g. dtz-objectstore |  |
**body** | Option<**Vec<u8>**> |  |  |

### Return type

 (empty response body)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: application/octet-stream
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stats

> models::Stats stats()
get service statistics

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::Stats**](Stats.md)

### Authorization

[dtz_auth2](../README.md#dtz_auth2), [dtz_auth](../README.md#dtz_auth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

