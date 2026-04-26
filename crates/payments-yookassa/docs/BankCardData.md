# BankCardData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**first6** | Option<**String**> | Первые 6 цифр номера карты (BIN). При оплате картой, сохраненной в ЮKassa: https://yookassa.ru/developers/payment-acceptance/scenario-extensions/recurring-payments/basics и других сервисах, переданный BIN может не соответствовать значениям last4, expiry_year, expiry_month. | [optional]
**last4** | **String** | Последние 4 цифры номера карты. | 
**expiry_year** | **String** | Срок действия, год, YYYY. | 
**expiry_month** | **String** | Срок действия, месяц, MM. | 
**card_type** | [**models::BankCardType**](BankCardType.md) |  | 
**card_product** | Option<[**models::BankCardProduct**](BankCardProduct.md)> |  | [optional]
**issuer_country** | Option<**String**> | Код страны, в которой выпущена карта. Передается в формате ISO-3166 alpha-2: https://www.iso.org/obp/ui/#iso:pub:PUB500001:en. Пример: RU. | [optional]
**issuer_name** | Option<**String**> | Наименование банка, выпустившего карту. | [optional]
**source** | Option<[**models::BankCardDataSource**](BankCardDataSource.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


