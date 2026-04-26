# Refund

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | Идентификатор возврата платежа в ЮKassa. | 
**payment_id** | **String** | Идентификатор платежа в ЮKassa. | 
**status** | [**models::RefundStatus**](RefundStatus.md) |  | 
**cancellation_details** | Option<[**models::RefundCancellationDetails**](RefundCancellationDetails.md)> |  | [optional]
**receipt_registration** | Option<[**models::ReceiptRegistrationStatus**](ReceiptRegistrationStatus.md)> | Статус регистрации чека. Возможные значения: pending — данные в обработке; succeeded — чек успешно зарегистрирован; canceled — чек зарегистрировать не удалось; если используете Чеки от ЮKassa: https://yookassa.ru/developers/payment-acceptance/receipts/54fz/yoomoney/basics, обратитесь в техническую поддержку, в остальных случаях сформируйте чек вручную. Присутствует, если вы используете решения ЮKassa для отправки чеков в налоговую: https://yookassa.ru/developers/payment-acceptance/receipts/basics. | [optional]
**created_at** | **String** | Время создания возврата. Указывается по UTC: https://ru.wikipedia.org/wiki/%D0%92%D1%81%D0%B5%D0%BC%D0%B8%D1%80%D0%BD%D0%BE%D0%B5_%D0%BA%D0%BE%D0%BE%D1%80%D0%B4%D0%B8%D0%BD%D0%B8%D1%80%D0%BE%D0%B2%D0%B0%D0%BD%D0%BD%D0%BE%D0%B5_%D0%B2%D1%80%D0%B5%D0%BC%D1%8F и передается в формате ISO 8601: https://en.wikipedia.org/wiki/ISO_8601, например 2017-11-03T11:52:31.827Z | 
**amount** | [**models::MonetaryAmount**](MonetaryAmount.md) | Сумма, возвращенная пользователю. | 
**description** | Option<**String**> | Основание для возврата денег пользователю. | [optional]
**sources** | Option<[**Vec<models::RefundSourcesData>**](RefundSourcesData.md)> | Данные о том, с какого магазина и какую сумму нужно удержать для проведения возврата. Присутствует, если вы используете Сплитование платежей: https://yookassa.ru/developers/solutions-for-platforms/split-payments/basics. | [optional]
**deal** | Option<[**models::RefundDealInfo**](RefundDealInfo.md)> |  | [optional]
**refund_method** | Option<[**models::RefundRefundMethod**](RefundRefundMethod.md)> |  | [optional]
**refund_authorization_details** | Option<[**models::RefundAuthorizationDetails**](RefundAuthorizationDetails.md)> |  | [optional]
**metadata** | Option<**std::collections::HashMap<String, String>**> | Любые дополнительные данные, которые нужны вам для работы (например, ваш внутренний идентификатор заказа). Передаются в виде набора пар «ключ-значение» и возвращаются в ответе от ЮKassa. Ограничения: максимум 16 ключей, имя ключа не больше 32 символов, значение ключа не больше 512 символов, тип данных — строка в формате UTF-8. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


