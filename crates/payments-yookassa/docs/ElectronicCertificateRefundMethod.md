# ElectronicCertificateRefundMethod

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | [**models::RefundMethodType**](RefundMethodType.md) |  | 
**electronic_certificate** | Option<[**models::ElectronicCertificateRefundDataResponse**](ElectronicCertificateRefundDataResponse.md)> |  | [optional]
**articles** | Option<[**Vec<models::ElectronicCertificateRefundArticle>**](ElectronicCertificateRefundArticle.md)> | Корзина возврата — список возвращаемых товаров, для оплаты которых использовался электронный сертификат. Присутствует, если оплата была на готовой странице ЮKassa: https://yookassa.ru/developers/payment-acceptance/integration-scenarios/manual-integration/other/electronic-certificate/ready-made-payment-form. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


