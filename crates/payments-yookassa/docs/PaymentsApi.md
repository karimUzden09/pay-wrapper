# \PaymentsApi

All URIs are relative to *https://api.yookassa.ru/v3*

Method | HTTP request | Description
------------- | ------------- | -------------
[**payments_get**](PaymentsApi.md#payments_get) | **GET** /payments | List payments
[**payments_payment_id_cancel_post**](PaymentsApi.md#payments_payment_id_cancel_post) | **POST** /payments/{payment_id}/cancel | Cancel a payment
[**payments_payment_id_capture_post**](PaymentsApi.md#payments_payment_id_capture_post) | **POST** /payments/{payment_id}/capture | Capture a payment
[**payments_payment_id_get**](PaymentsApi.md#payments_payment_id_get) | **GET** /payments/{payment_id} | Get payment information
[**payments_post**](PaymentsApi.md#payments_post) | **POST** /payments | Create a payment



## payments_get

> models::PaymentList payments_get(created_at_gte, created_at_gt, created_at_lte, created_at_lt, captured_at_gte, captured_at_gt, captured_at_lte, captured_at_lt, payment_method, status, limit, cursor)
List payments

Use this request to get a list of payments. You can download payments created over the last 3 years. You can filter the list by specified criteria. More about working with lists: https://yookassa.ru/developers/using-api/lists

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**created_at_gte** | Option<**String**> | Фильтр по времени создания: время должно быть больше указанного значения или равно ему («с такого-то момента включительно»). Указывается в формате ISO 8601: https://en.wikipedia.org/wiki/ISO_8601. Пример: created_at.gte=2018-07-18T10:51:18.139Z |  |
**created_at_gt** | Option<**String**> | Фильтр по времени создания: время должно быть больше указанного значения («с такого-то момента, не включая его»). Указывается в формате ISO 8601: https://en.wikipedia.org/wiki/ISO_8601. Пример: created_at.gt=2018-07-18T10:51:18.139Z |  |
**created_at_lte** | Option<**String**> | Фильтр по времени создания: время должно быть меньше указанного значения или равно ему («по такой-то момент включительно»). Указывается в формате ISO 8601: https://en.wikipedia.org/wiki/ISO_8601. Пример: created_at.lte=2018-07-18T10:51:18.139Z |  |
**created_at_lt** | Option<**String**> | Фильтр по времени создания: время должно быть меньше указанного значения («по такой-то момент, не включая его»). Указывается в формате ISO 8601: https://en.wikipedia.org/wiki/ISO_8601. Пример: created_at.lt=2018-07-18T10:51:18.139Z |  |
**captured_at_gte** | Option<**String**> | Filter by time of payment capture: time must be greater than the specified value or equal (\"from a certain moment inclusive\"). Specified in the ISO 8601: https://en.wikipedia.org/wiki/ISO_8601 format. Example: captured_at.gte=2018-07-18T10:51:18.139Z |  |
**captured_at_gt** | Option<**String**> | Filter by time of payment capture: time must be greater than the specified value (\"from a certain moment exclusive\"). Specified in the ISO 8601: https://en.wikipedia.org/wiki/ISO_8601 format. Example: captured_at.gt=2018-07-18T10:51:18.139Z |  |
**captured_at_lte** | Option<**String**> | Filter by time of payment capture: time must be less than the specified value or equal (\"until a certain moment inclusive\"). Specified in the ISO 8601: https://en.wikipedia.org/wiki/ISO_8601 format. Example: captured_at.lte=2018-07-18T10:51:18.139Z |  |
**captured_at_lt** | Option<**String**> | Filter by time of payment capture: time must be less than the specified value (\"until a certain moment exclusive\") Specified in the ISO 8601: https://en.wikipedia.org/wiki/ISO_8601 format. Example: captured_at.lt=2018-07-18T10:51:18.139Z |  |
**payment_method** | Option<[**PaymentMethodType**](PaymentMethodType.md)> | Filter by payment method: https://yookassa.ru/developers/payment-acceptance/getting-started/payment-methods#all code. Example: payment_method=bank_card |  |
**status** | Option<[**PaymentStatus**](PaymentStatus.md)> | Filter by payment status: https://yookassa.ru/developers/payment-acceptance/getting-started/payment-process#lifecycle. Example: status=succeeded |  |
**limit** | Option<**i32**> | Размер выдачи результатов запроса — количество объектов, передаваемых в ответе. Возможные значения: от 1 до 100. Пример: limit=50 Значение по умолчанию: 10 |  |[default to 10]
**cursor** | Option<**String**> | Указатель на следующий фрагмент списка. Пример: cursor=37a5c87d-3984-51e8-a7f3-8de646d39ec15 В качестве указателя необходимо использовать значение параметра next_cursor, полученное в ответе на предыдущий запрос. Используется, если в списке больше объектов, чем может поместиться в выдаче (limit), и конец выдачи не достигнут. Пример использования: https://yookassa.ru/developers/using-api/lists#pagination |  |

### Return type

[**models::PaymentList**](PaymentList.md)

### Authorization

[OAuth2](../README.md#OAuth2), [BasicAuth](../README.md#BasicAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## payments_payment_id_cancel_post

> models::Payment payments_payment_id_cancel_post(payment_id, idempotence_key)
Cancel a payment

Cancel payments with the waiting_for_capture status. Payment cancelation means you are not ready to dispatch a product or to provide a service to the user. Once you cancel the payment, we will start returning the money to the payer’s account. If the payment was made from a bank card, a YooMoney wallet, or via SberPay, the money will be refunded instantly. If the payment was made using other payment methods, the process can take up to several days. More about capturing and canceling payments: https://yookassa.ru/developers/payment-acceptance/getting-started/payment-process#capture-and-cancel

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**payment_id** | **String** | Идентификатор платежа. | [required] |
**idempotence_key** | **String** |  | [required] |[default to 2e1da982-1bb1-41f0-b9cf-758cc8bcf069]

### Return type

[**models::Payment**](Payment.md)

### Authorization

[OAuth2](../README.md#OAuth2), [BasicAuth](../README.md#BasicAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## payments_payment_id_capture_post

> models::Payment payments_payment_id_capture_post(payment_id, idempotence_key, payment_capture_request)
Capture a payment

Confirm you’re ready to accept the payment. Once the payment is captured, the status will change to succeeded. After that, you can provide the customer with the product or service. You can only capture payments with the waiting_for_capture status, and only for a certain amount of time (depending on the payment method). If you do not capture the payment within the allotted time, the status will change to canceled, and the money will be returned to the user. More about capturing and canceling payments: https://yookassa.ru/developers/payment-acceptance/getting-started/payment-process#capture-and-cancel

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**payment_id** | **String** | Идентификатор платежа. | [required] |
**idempotence_key** | **String** |  | [required] |[default to 2e1da982-1bb1-41f0-b9cf-758cc8bcf069]
**payment_capture_request** | [**PaymentCaptureRequest**](PaymentCaptureRequest.md) |  | [required] |

### Return type

[**models::Payment**](Payment.md)

### Authorization

[OAuth2](../README.md#OAuth2), [BasicAuth](../README.md#BasicAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## payments_payment_id_get

> models::Payment payments_payment_id_get(payment_id)
Get payment information

This request allows you to get the information about the current payment status by its unique ID.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**payment_id** | **String** | Идентификатор платежа. | [required] |

### Return type

[**models::Payment**](Payment.md)

### Authorization

[OAuth2](../README.md#OAuth2), [BasicAuth](../README.md#BasicAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## payments_post

> models::Payment payments_post(idempotence_key, create_payment_request)
Create a payment

To accept a payment, you need to create a payment object: https://yookassa.ru/developers/api#payment_object, Payment. It contains all the necessary payment information (amount, currency, and status). Payments have a linear life cycle, going from one status to the next sequentially.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**idempotence_key** | **String** |  | [required] |[default to 2e1da982-1bb1-41f0-b9cf-758cc8bcf069]
**create_payment_request** | [**CreatePaymentRequest**](CreatePaymentRequest.md) |  | [required] |

### Return type

[**models::Payment**](Payment.md)

### Authorization

[OAuth2](../README.md#OAuth2), [BasicAuth](../README.md#BasicAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

