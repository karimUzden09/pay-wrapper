# PaymentMethodElectronicCertificate

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | [**models::PaymentMethodType**](PaymentMethodType.md) |  | 
**id** | **String** | Payment method ID. | 
**saved** | **bool** | Признак сохранения способа оплаты для автоплатежей: https://yookassa.ru/developers/payment-acceptance/scenario-extensions/recurring-payments/pay-with-saved. Возможные значения: * true — способ оплаты сохранен для автоплатежей и выплат; * false — способ оплаты не сохранен. | 
**status** | [**models::PaymentMethodStatus**](PaymentMethodStatus.md) | Статус проверки и сохранения способа оплаты. Возможные значения: * pending — ожидает действий от пользователя; * active — способ оплаты сохранен, его можно использовать для автоплатежей или выплат; * inactive — способ оплаты не сохранен: возникла ошибка или не было попытки сохранения способа оплаты. | 
**title** | Option<**String**> | Название способа оплаты. | [optional]
**card** | Option<[**models::BankCardData**](BankCardData.md)> | Данные банковской карты «Мир». | [optional]
**electronic_certificate** | Option<[**models::ElectronicCertificatePayment**](ElectronicCertificatePayment.md)> |  | [optional]
**articles** | Option<[**Vec<models::ElectronicCertificateApprovedPaymentArticle>**](ElectronicCertificateApprovedPaymentArticle.md)> | Одобренная корзина покупки — список товаров, одобренных к оплате по электронному сертификату. Присутствует только при оплате на готовой странице ЮKassa: https://yookassa.ru/developers/payment-acceptance/integration-scenarios/manual-integration/other/electronic-certificate/ready-made-payment-form. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


