# PayoutStatementRecipientPersonalDataRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | [**models::PersonalDataType**](PersonalDataType.md) |  | 
**metadata** | Option<**std::collections::HashMap<String, String>**> | Любые дополнительные данные, которые нужны вам для работы (например, ваш внутренний идентификатор заказа). Передаются в виде набора пар «ключ-значение» и возвращаются в ответе от ЮKassa. Ограничения: максимум 16 ключей, имя ключа не больше 32 символов, значение ключа не больше 512 символов, тип данных — строка в формате UTF-8. | [optional]
**last_name** | **String** | Фамилия пользователя. | 
**first_name** | **String** | Имя пользователя. | 
**middle_name** | Option<**String**> | Отчество пользователя. Обязательный параметр, если есть в паспорте. | [optional]
**birthdate** | [**String**](String.md) | Дата рождения. Передается в формате ISO 8601: https://en.wikipedia.org/wiki/ISO_8601 | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


