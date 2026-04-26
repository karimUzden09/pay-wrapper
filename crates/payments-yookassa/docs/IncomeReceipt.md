# IncomeReceipt

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**service_name** | **String** | Описание услуги, оказанной получателем выплаты. Не более 50 символов. | 
**npd_receipt_id** | Option<**String**> | Идентификатор чека в сервисе. Пример: 208jd98zqe | [optional]
**url** | Option<**String**> | Ссылка на зарегистрированный чек. Пример: https://www.nalog.gov.ru/api/v1/receipt/<Идентификатор чека>/print | [optional]
**amount** | Option<[**models::MonetaryAmount**](MonetaryAmount.md)> | Сумма, указанная в чеке. Присутствует, если в запросе передавалась сумма для печати в чеке. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


