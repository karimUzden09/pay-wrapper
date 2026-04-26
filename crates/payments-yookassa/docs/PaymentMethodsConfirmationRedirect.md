# PaymentMethodsConfirmationRedirect

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | [**models::PaymentMethodsConfirmationType**](PaymentMethodsConfirmationType.md) |  | 
**confirmation_url** | **String** | URL, на который необходимо перенаправить пользователя для подтверждения привязки. | 
**enforce** | Option<**bool**> | Запрос на проведение привязки с аутентификацией по 3-D Secure. Будет работать, если оплату банковской картой вы по умолчанию принимаете без подтверждения платежа пользователем. В остальных случаях аутентификацией по 3-D Secure будет управлять ЮKassa. Если хотите принимать платежи и создавать привязки без дополнительного подтверждения пользователем, напишите вашему менеджеру ЮKassa. | [optional]
**return_url** | Option<**String**> | URL, на который вернется пользователь после подтверждения или отмены привязки на веб-странице. Не более 2048 символов. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


