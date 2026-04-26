# PayoutCardData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**first6** | **String** | Первые 6 цифр номера карты (BIN). | 
**last4** | **String** | Последние 4 цифры номера карты. | 
**card_type** | [**models::BankCardType**](BankCardType.md) |  | 
**issuer_country** | Option<**String**> | Код страны, в которой выпущена карта. Передается в формате ISO-3166 alpha-2: https://www.iso.org/obp/ui/#iso:pub:PUB500001:en. Пример: RU. | [optional]
**issuer_name** | Option<**String**> | Наименование банка, выпустившего карту. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


