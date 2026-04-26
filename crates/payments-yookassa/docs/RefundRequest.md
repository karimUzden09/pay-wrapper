# RefundRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**payment_id** | **String** | Идентификатор платежа в ЮKassa. | 
**amount** | [**models::MonetaryAmount**](MonetaryAmount.md) | The amount that must be refunded to the user. The amount is specified with the currency code. It should match the currency of your subaccount (recipient.gateway_id) if you separate payment flows, or the currency of the account (shopId in the Merchant Profile) if you don't. | 
**description** | Option<**String**> | Комментарий к возврату, основание для возврата денег пользователю. | [optional]
**receipt** | Option<[**models::ReceiptData**](ReceiptData.md)> |  | [optional]
**sources** | Option<[**Vec<models::RefundSourcesData>**](RefundSourcesData.md)> | Данные о том, с какого магазина и какую сумму нужно удержать для проведения возврата. Необходимо передавать, если вы используете Сплитование платежей: https://yookassa.ru/developers/solutions-for-platforms/split-payments/basics. Сейчас в этом параметре можно передать данные только одного магазина. | [optional]
**deal** | Option<[**models::RefundDealData**](RefundDealData.md)> |  | [optional]
**refund_method_data** | Option<[**models::ElectronicCertificateRefundMethodData**](ElectronicCertificateRefundMethodData.md)> |  | [optional]
**metadata** | Option<**std::collections::HashMap<String, String>**> | Любые дополнительные данные, которые нужны вам для работы (например, ваш внутренний идентификатор заказа). Передаются в виде набора пар «ключ-значение» и возвращаются в ответе от ЮKassa. Ограничения: максимум 16 ключей, имя ключа не больше 32 символов, значение ключа не больше 512 символов, тип данных — строка в формате UTF-8. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


