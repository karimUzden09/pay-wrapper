# InvalidCredentials

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | Option<**Type**> | Тип объекта. (enum: error) | [optional]
**id** | Option<**String**> | Идентификатор ошибки. Используйте его, если возникла необходимость обратиться в техническую поддержку. | [optional]
**description** | Option<**String**> | Подробное описание ошибки. | [optional]
**parameter** | Option<**String**> | Название параметра, из-за которого произошла ошибка. | [optional]
**retry_after** | Option<**i32**> | Рекомендуемое количество миллисекунд, спустя которое следует повторить запрос. | [optional]
**code** | Option<**Code**> | Код ошибки (enum: invalid_credentials) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


