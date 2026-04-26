# PaymentMethodB2bSberbank

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | [**models::PaymentMethodType**](PaymentMethodType.md) |  | 
**id** | **String** | Payment method ID. | 
**saved** | **bool** | Признак сохранения способа оплаты для автоплатежей: https://yookassa.ru/developers/payment-acceptance/scenario-extensions/recurring-payments/pay-with-saved. Возможные значения: * true — способ оплаты сохранен для автоплатежей и выплат; * false — способ оплаты не сохранен. | 
**status** | [**models::PaymentMethodStatus**](PaymentMethodStatus.md) | Статус проверки и сохранения способа оплаты. Возможные значения: * pending — ожидает действий от пользователя; * active — способ оплаты сохранен, его можно использовать для автоплатежей или выплат; * inactive — способ оплаты не сохранен: возникла ошибка или не было попытки сохранения способа оплаты. | 
**title** | Option<**String**> | Название способа оплаты. | [optional]
**payment_purpose** | **String** | Назначение платежа (не больше 210 символов). | 
**vat_data** | [**models::PaymentMethodB2bSberbankAllOfVatData**](PaymentMethodB2bSberbankAllOfVatData.md) |  | 
**payer_bank_details** | Option<[**models::B2bSberbankPayerBankDetails**](B2bSberbankPayerBankDetails.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


