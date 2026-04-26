# Transfer

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**account_id** | **String** | ID of the store in favor of which you're accepting the receipt. Provided by YooMoney, displayed in the Sellers: https://yookassa.ru/my/marketplace/sellers section of your Merchant Profile (shopId column). | 
**amount** | [**models::TransferAmount**](TransferAmount.md) |  | 
**status** | [**models::TransferStatus**](TransferStatus.md) |  | 
**platform_fee_amount** | Option<[**models::TransferPlatformFeeAmount**](TransferPlatformFeeAmount.md)> |  | [optional]
**description** | Option<**String**> | Transaction description (up to 128 characters), which the seller will see in the YooMoney Merchant Profile. Example: \"Marketplace order No. 72\". | [optional]
**metadata** | Option<**std::collections::HashMap<String, String>**> | Любые дополнительные данные, которые нужны вам для работы (например, ваш внутренний идентификатор заказа). Передаются в виде набора пар «ключ-значение» и возвращаются в ответе от ЮKassa. Ограничения: максимум 16 ключей, имя ключа не больше 32 символов, значение ключа не больше 512 символов, тип данных — строка в формате UTF-8. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


