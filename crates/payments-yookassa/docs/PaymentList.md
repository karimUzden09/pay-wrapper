# PaymentList

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **Type** | Формат выдачи результатов запроса. Возможное значение: list (список). (enum: list) | 
**items** | [**Vec<models::Payment>**](Payment.md) |  | 
**next_cursor** | Option<**String**> | Указатель на следующий фрагмент списка. Обязательный параметр, если размер списка больше размера выдачи (limit) и конец выдачи не достигнут. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


