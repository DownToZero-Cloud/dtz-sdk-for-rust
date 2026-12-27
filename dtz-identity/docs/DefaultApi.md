# \DefaultApi

All URIs are relative to *https://identity.dtz.rocks/api/2021-02-21*

Method | HTTP request | Description
------------- | ------------- | -------------
[**assign_concrete_role**](DefaultApi.md#assign_concrete_role) | **POST** /me/roles/{roleId} | assign an existing concrete role to the current identity
[**assume_identity**](DefaultApi.md#assume_identity) | **POST** /identity/assume | assume identity
[**authenticate_apikey**](DefaultApi.md#authenticate_apikey) | **POST** /auth/apikey | authenticate with apikey
[**change_authentication**](DefaultApi.md#change_authentication) | **POST** /authentication | update the user authentication, aka change you password or default context
[**check_identity**](DefaultApi.md#check_identity) | **POST** /identity/check | checks whether an identity exists
[**create_api_key**](DefaultApi.md#create_api_key) | **POST** /me/identity/apikey | create api key
[**create_concrete_role_for_context**](DefaultApi.md#create_concrete_role_for_context) | **POST** /roles/context/{contextId} | create role from abstract role (template)
[**delete_api_key**](DefaultApi.md#delete_api_key) | **DELETE** /me/identity/apikey/{apikey} | delete api key
[**delete_context_roles**](DefaultApi.md#delete_context_roles) | **DELETE** /context/{context_id} | delete all roles attached to this context
[**delete_identity**](DefaultApi.md#delete_identity) | **DELETE** /me/identity | delete current identity
[**get_abstract_roles**](DefaultApi.md#get_abstract_roles) | **GET** /roles | get roles which are abstract - not assigned to any context or identity
[**get_account_email**](DefaultApi.md#get_account_email) | **GET** /me/email | Get account email
[**get_account_stats**](DefaultApi.md#get_account_stats) | **GET** /me | get account stats
[**get_concrete_roles_for_context**](DefaultApi.md#get_concrete_roles_for_context) | **GET** /roles/context/{contextId} | get roles for a certain context id
[**get_concrete_roles_for_identity**](DefaultApi.md#get_concrete_roles_for_identity) | **GET** /roles/identity/{identityId} | get roles for a certain identity id
[**get_role_assignment**](DefaultApi.md#get_role_assignment) | **GET** /roles/{roleId}/identity | get all indentities which have this role assigned to
[**list_authentication**](DefaultApi.md#list_authentication) | **GET** /authentication | list user authentications
[**list_available_contexts**](DefaultApi.md#list_available_contexts) | **GET** /context | get a list of contexts that the user has access to
[**list_identity**](DefaultApi.md#list_identity) | **GET** /identity | get a list of all available identities
[**new_context**](DefaultApi.md#new_context) | **POST** /context/{context_id}/new | create identity requirements for a new context
[**new_database_identity**](DefaultApi.md#new_database_identity) | **POST** /identity/database | creates the dedicated database identity of a postgres role in the current context
[**new_identity**](DefaultApi.md#new_identity) | **POST** /identity | creates a new identity in the current context
[**oauth_authorize**](DefaultApi.md#oauth_authorize) | **GET** /oauth/authorize | oauth authorize
[**oauth_authorize_post**](DefaultApi.md#oauth_authorize_post) | **POST** /oauth/authorize | oauth authorize
[**oauth_register**](DefaultApi.md#oauth_register) | **POST** /oauth/register | register oauth client
[**oauth_token**](DefaultApi.md#oauth_token) | **POST** /oauth/token | oauth token request
[**oauth_userinfo**](DefaultApi.md#oauth_userinfo) | **GET** /oauth/userinfo | get user information from oauth token
[**revoke_role_assignment**](DefaultApi.md#revoke_role_assignment) | **DELETE** /roles/{roleId}/identity/{identityId} | revoke a context role assignment from an identity
[**share_concrete_role**](DefaultApi.md#share_concrete_role) | **POST** /roles/{roleId}/share | sharing a role with another identity
[**token_refresh**](DefaultApi.md#token_refresh) | **POST** /token/refresh | token refresh, this operation is also used to switch context
[**unassign_concrete_role**](DefaultApi.md#unassign_concrete_role) | **DELETE** /me/roles/{roleId} | remove assignment of a concrete role from current identity
[**update_api_key_alias**](DefaultApi.md#update_api_key_alias) | **PATCH** /me/identity/apikey/{apikey} | update the api key alias
[**user_login**](DefaultApi.md#user_login) | **POST** /token/auth | user login
[**user_signup**](DefaultApi.md#user_signup) | **POST** /signup | create a new identity with the given email as account email, also create an authentication with the given credentials to allow a login, creates a default context
[**user_signup_with_redirect**](DefaultApi.md#user_signup_with_redirect) | **POST** /signup_with_redirect | the same as /signup, kept for older pages



## assign_concrete_role

> assign_concrete_role(role_id)
assign an existing concrete role to the current identity

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**role_id** | **dtz_identifier::RoleId** | role id | [required] |

### Return type

 (empty response body)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## assume_identity

> models::TokenResponse assume_identity(assume_identity_request)
assume identity

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**assume_identity_request** | Option<[**AssumeIdentityRequest**](AssumeIdentityRequest.md)> | assume different identity |  |

### Return type

[**models::TokenResponse**](TokenResponse.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## authenticate_apikey

> models::TokenResponse authenticate_apikey(apikey_request)
authenticate with apikey

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**apikey_request** | Option<[**ApikeyRequest**](ApikeyRequest.md)> |  |  |

### Return type

[**models::TokenResponse**](TokenResponse.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## change_authentication

> change_authentication(change_authentication_request)
update the user authentication, aka change you password or default context

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**change_authentication_request** | Option<[**ChangeAuthenticationRequest**](ChangeAuthenticationRequest.md)> | update an existing authentication |  |

### Return type

 (empty response body)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## check_identity

> models::CheckIdentity200Response check_identity(check_identity_request)
checks whether an identity exists

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**check_identity_request** | Option<[**CheckIdentityRequest**](CheckIdentityRequest.md)> | checking for existing identity |  |

### Return type

[**models::CheckIdentity200Response**](checkIdentity_200_response.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_api_key

> String create_api_key(create_api_key_request)
create api key

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_api_key_request** | [**CreateApiKeyRequest**](CreateApiKeyRequest.md) | api key creation | [required] |

### Return type

**String**

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: text/plain

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_concrete_role_for_context

> models::ContextRole create_concrete_role_for_context(context_id, create_concrete_role_for_context_request)
create role from abstract role (template)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**context_id** | **dtz_identifier::ContextId** | context id | [required] |
**create_concrete_role_for_context_request** | Option<[**CreateConcreteRoleForContextRequest**](CreateConcreteRoleForContextRequest.md)> |  |  |

### Return type

[**models::ContextRole**](ContextRole.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_api_key

> delete_api_key(apikey)
delete api key

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**apikey** | **String** | api key | [required] |

### Return type

 (empty response body)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_context_roles

> delete_context_roles(context_id)
delete all roles attached to this context

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**context_id** | **String** | context_id | [required] |

### Return type

 (empty response body)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_identity

> delete_identity()
delete current identity

### Parameters

This endpoint does not need any parameter.

### Return type

 (empty response body)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_abstract_roles

> models::GetAbstractRoles200Response get_abstract_roles()
get roles which are abstract - not assigned to any context or identity

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetAbstractRoles200Response**](getAbstractRoles_200_response.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_account_email

> models::GetAccountEmail200Response get_account_email()
Get account email

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetAccountEmail200Response**](getAccountEmail_200_response.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_account_stats

> models::GetAccountStats200Response get_account_stats()
get account stats

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetAccountStats200Response**](getAccountStats_200_response.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_concrete_roles_for_context

> models::GetConcreteRolesForContext200Response get_concrete_roles_for_context(context_id)
get roles for a certain context id

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**context_id** | **dtz_identifier::ContextId** | context id | [required] |

### Return type

[**models::GetConcreteRolesForContext200Response**](getConcreteRolesForContext_200_response.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_concrete_roles_for_identity

> models::GetConcreteRolesForIdentity200Response get_concrete_roles_for_identity(identity_id)
get roles for a certain identity id

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**identity_id** | **dtz_identifier::IdentityId** | identity id | [required] |

### Return type

[**models::GetConcreteRolesForIdentity200Response**](getConcreteRolesForIdentity_200_response.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_role_assignment

> Vec<models::RoleAssignmentEntry> get_role_assignment(role_id)
get all indentities which have this role assigned to

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**role_id** | **dtz_identifier::RoleId** | role id | [required] |

### Return type

[**Vec<models::RoleAssignmentEntry>**](RoleAssignmentEntry.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_authentication

> models::ListAuthentication200Response list_authentication()
list user authentications

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::ListAuthentication200Response**](listAuthentication_200_response.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_available_contexts

> Vec<models::ListAvailableContexts200ResponseInner> list_available_contexts()
get a list of contexts that the user has access to

### Parameters

This endpoint does not need any parameter.

### Return type

[**Vec<models::ListAvailableContexts200ResponseInner>**](listAvailableContexts_200_response_inner.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_identity

> models::ListIdentity200Response list_identity()
get a list of all available identities

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::ListIdentity200Response**](listIdentity_200_response.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## new_context

> new_context(context_id, new_context_request)
create identity requirements for a new context

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**context_id** | **dtz_identifier::ContextId** | context_id | [required] |
**new_context_request** | Option<[**NewContextRequest**](NewContextRequest.md)> | context creation request |  |

### Return type

 (empty response body)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## new_database_identity

> models::NewDatabaseIdentity200Response new_database_identity(new_database_identity_request)
creates the dedicated database identity of a postgres role in the current context

the identity `{role}@{contextId}.dtz.rocks` holds exactly one role, the scope `https://dtz.rocks/postgres/{role}/{contextId}`, and nothing a platform api accepts. the launcher mints its token for a container whose definition names the role, and the pam module of the database accepts that token as the password of the role. the caller may assume the identity afterwards 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**new_database_identity_request** | Option<[**NewDatabaseIdentityRequest**](NewDatabaseIdentityRequest.md)> | the postgres role |  |

### Return type

[**models::NewDatabaseIdentity200Response**](newDatabaseIdentity_200_response.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## new_identity

> models::ListIdentity200ResponseIdentitiesInner new_identity(new_identity_request)
creates a new identity in the current context

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**new_identity_request** | Option<[**NewIdentityRequest**](NewIdentityRequest.md)> | create identity request |  |

### Return type

[**models::ListIdentity200ResponseIdentitiesInner**](listIdentity_200_response_identities_inner.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## oauth_authorize

> oauth_authorize(response_type, client_id, redirect_uri, scope, state, nonce)
oauth authorize

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**response_type** | **String** |  | [required] |
**client_id** | **String** |  | [required] |
**redirect_uri** | **String** |  | [required] |
**scope** | **String** |  | [required] |
**state** | Option<**String**> |  |  |
**nonce** | Option<**String**> |  |  |

### Return type

 (empty response body)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## oauth_authorize_post

> oauth_authorize_post(response_type, client_id, redirect_uri, scope, state, nonce)
oauth authorize

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**response_type** | **String** |  | [required] |
**client_id** | **String** |  | [required] |
**redirect_uri** | **String** |  | [required] |
**scope** | **String** |  | [required] |
**state** | Option<**String**> |  |  |
**nonce** | Option<**String**> |  |  |

### Return type

 (empty response body)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## oauth_register

> models::OauthRegister200Response oauth_register(oauth_register_request)
register oauth client

register a new oauth client application

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**oauth_register_request** | [**OauthRegisterRequest**](OauthRegisterRequest.md) |  | [required] |

### Return type

[**models::OauthRegister200Response**](oauthRegister_200_response.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## oauth_token

> models::TokenResponse oauth_token(grant_type, client_id, client_secret, redirect_uri, code)
oauth token request

oauth token request

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**grant_type** | **String** |  | [required] |
**client_id** | **String** |  | [required] |
**client_secret** | **String** |  | [required] |
**redirect_uri** | **String** |  | [required] |
**code** | **String** |  | [required] |

### Return type

[**models::TokenResponse**](TokenResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## oauth_userinfo

> std::collections::HashMap<String, serde_json::Value> oauth_userinfo()
get user information from oauth token

returns the decoded JWT token content containing user information

### Parameters

This endpoint does not need any parameter.

### Return type

[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## revoke_role_assignment

> revoke_role_assignment(role_id, identity_id)
revoke a context role assignment from an identity

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**role_id** | **dtz_identifier::RoleId** | role id | [required] |
**identity_id** | **dtz_identifier::IdentityId** | identity id | [required] |

### Return type

 (empty response body)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## share_concrete_role

> share_concrete_role(role_id, check_identity_request)
sharing a role with another identity

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**role_id** | **dtz_identifier::RoleId** | role id | [required] |
**check_identity_request** | [**CheckIdentityRequest**](CheckIdentityRequest.md) |  | [required] |

### Return type

 (empty response body)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## token_refresh

> models::TokenResponse token_refresh(change_context_request)
token refresh, this operation is also used to switch context

this operation either returns a new token or a new token for a different context. Switching to an unknown context or a context unavailable to the current identity fails.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**change_context_request** | [**ChangeContextRequest**](ChangeContextRequest.md) |  | [required] |

### Return type

[**models::TokenResponse**](TokenResponse.md)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## unassign_concrete_role

> unassign_concrete_role(role_id)
remove assignment of a concrete role from current identity

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**role_id** | **dtz_identifier::RoleId** | role id | [required] |

### Return type

 (empty response body)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_api_key_alias

> update_api_key_alias(apikey, update_api_key_alias_request)
update the api key alias

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**apikey** | **String** | api key | [required] |
**update_api_key_alias_request** | Option<[**UpdateApiKeyAliasRequest**](UpdateApiKeyAliasRequest.md)> |  |  |

### Return type

 (empty response body)

### Authorization

[dtz_oauth](../README.md#dtz_oauth), [dtz_apikey](../README.md#dtz_apikey), [dtz-cookie](../README.md#dtz-cookie)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_login

> models::TokenResponse user_login(auth_request)
user login

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**auth_request** | [**AuthRequest**](AuthRequest.md) | login | [required] |

### Return type

[**models::TokenResponse**](TokenResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_signup

> models::ErrorResponse user_signup(signup_request)
create a new identity with the given email as account email, also create an authentication with the given credentials to allow a login, creates a default context

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**signup_request** | [**SignupRequest**](SignupRequest.md) | signup | [required] |

### Return type

[**models::ErrorResponse**](ErrorResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## user_signup_with_redirect

> models::ErrorResponse user_signup_with_redirect(signup_request)
the same as /signup, kept for older pages

Creates a new identity and its user authentication, which wait for a manual approval. It answers like `/signup`; no OAuth code is issued any more. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**signup_request** | [**SignupRequest**](SignupRequest.md) | signup | [required] |

### Return type

[**models::ErrorResponse**](ErrorResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

