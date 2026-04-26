# SavePaymentMethodBankCard

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | [**models::SavePaymentMethodType**](SavePaymentMethodType.md) |  | 
**id** | **String** | Идентификатор сохраненного способа оплаты. | 
**saved** | **bool** | Признак сохранения способа оплаты для автоплатежей: https://yookassa.ru/developers/payment-acceptance/scenario-extensions/recurring-payments/pay-with-saved. Возможные значения: * true — способ оплаты сохранен для автоплатежей и выплат; * false — способ оплаты не сохранен. | 
**status** | [**models::PaymentMethodStatus**](PaymentMethodStatus.md) |  | 
**holder** | [**models::SavePaymentMethodHolder**](SavePaymentMethodHolder.md) |  | 
**title** | Option<**String**> | Название способа оплаты. | [optional]
**confirmation** | Option<[**models::PaymentMethodsConfirmationRedirect**](PaymentMethodsConfirmationRedirect.md)> |  | [optional]
**card** | Option<[**models::BankCardData**](BankCardData.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


