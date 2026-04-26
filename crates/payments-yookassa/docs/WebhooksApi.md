# \WebhooksApi

All URIs are relative to *https://api.yookassa.ru/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**webhooks_get**](WebhooksApi.md#webhooks_get) | **GET** /webhooks | Список созданных webhook
[**webhooks_post**](WebhooksApi.md#webhooks_post) | **POST** /webhooks | Создание webhook
[**webhooks_webhook_id_delete**](WebhooksApi.md#webhooks_webhook_id_delete) | **DELETE** /webhooks/{webhook_id} | Удаление webhook



## webhooks_get

> models::WebhookList webhooks_get()
Список созданных webhook

Запрос позволяет узнать, какие webhook есть для переданного OAuth-токена.

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::WebhookList**](WebhookList.md)

### Authorization

[OAuth2](../README.md#OAuth2), [BasicAuth](../README.md#BasicAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## webhooks_post

> models::Webhook webhooks_post(idempotence_key, create_webhook_request)
Создание webhook

Запрос позволяет подписаться на уведомления о событиях: https://yookassa.ru/developers/using-api/webhooks#events (например, переход платежа в статус succeeded). C помощью webhook можно подписаться только на события платежей и возвратов. Если вы хотите получать уведомления о нескольких событиях, вам нужно для каждого из них создать свой webhook. Для каждого OAuth-токена нужно создавать свой набор webhook.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**idempotence_key** | **String** |  | [required] |[default to 2e1da982-1bb1-41f0-b9cf-758cc8bcf069]
**create_webhook_request** | [**CreateWebhookRequest**](CreateWebhookRequest.md) |  | [required] |

### Return type

[**models::Webhook**](Webhook.md)

### Authorization

[OAuth2](../README.md#OAuth2), [BasicAuth](../README.md#BasicAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## webhooks_webhook_id_delete

> serde_json::Value webhooks_webhook_id_delete(webhook_id)
Удаление webhook

Запрос позволяет отписаться от уведомлений о событии для переданного OAuth-токена. Чтобы удалить webhook, вам нужно передать в запросе его идентификатор.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**webhook_id** | **String** | Идентификатор webhook-a. | [required] |[default to 1da5c87d-0984-50e8-a7f3-8de646dd9ec9]

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[OAuth2](../README.md#OAuth2), [BasicAuth](../README.md#BasicAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

