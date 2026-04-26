# PaymentMethodDataElectronicCertificate

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **Type** |  (enum: bank_card, cash, sberbank, tinkoff_bank, yoo_money, mobile_balance, b2b_sberbank, sbp, sber_loan, electronic_certificate, sber_bnpl) | 
**card** | Option<[**models::CardRequestDataWithCsc**](CardRequestDataWithCsc.md)> |  | [optional]
**electronic_certificate** | Option<[**models::ElectronicCertificatePaymentData**](ElectronicCertificatePaymentData.md)> |  | [optional]
**articles** | Option<[**Vec<models::ElectronicCertificateArticle>**](ElectronicCertificateArticle.md)> | Корзина покупки (в терминах НСПК) — список товаров, которые можно оплатить по сертификату. Необходимо передавать только при оплате на готовой странице ЮKassa: https://yookassa.ru/developers/payment-acceptance/integration-scenarios/manual-integration/other/electronic-certificate/ready-made-payment-form. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


