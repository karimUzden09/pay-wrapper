# SavePaymentMethodDataBankCard

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **Type** |  (enum: bank_card) | 
**holder** | Option<[**models::Recipient**](Recipient.md)> | Данные магазина, для которого сохраняется способ оплаты. | [optional]
**client_ip** | Option<**String**> | IPv4 или IPv6-адрес пользователя. Если не указан, используется IP-адрес TCP-подключения. | [optional]
**confirmation** | Option<[**models::PaymentMethodsConfirmationDataRedirect**](PaymentMethodsConfirmationDataRedirect.md)> |  | [optional]
**card** | Option<[**models::CardRequestDataWithCsc**](CardRequestDataWithCsc.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


