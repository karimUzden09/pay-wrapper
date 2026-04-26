# ElectronicCertificate

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**certificate_id** | **String** | Идентификатор сертификата. От 20 до 30 символов. | 
**tru_quantity** | **i32** | Количество единиц товара, которое одобрили для оплаты по этому электронному сертификату. | 
**available_compensation** | [**models::MonetaryAmount**](MonetaryAmount.md) | Максимально допустимая сумма, которую может покрыть электронный сертификат для оплаты одной единицы товара. Пример: сертификат может компенсировать максимум 1000 рублей для оплаты этого товара. | 
**applied_compensation** | [**models::MonetaryAmount**](MonetaryAmount.md) | Сумма, которую одобрили для оплаты по сертификату за одну единицу товара. Пример: из 1000 рублей одобрили 500 рублей для оплаты по сертификату. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


