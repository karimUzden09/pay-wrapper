# RefundCancellationDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**party** | **Party** | Участник процесса возврата, который принял решение отменить транзакцию. Перечень и описание возможных значений: https://yookassa.ru/developers/payment-acceptance/after-the-payment/refunds#declined-refunds-cancellation-details-party (enum: yoo_money, refund_network) | 
**reason** | **Reason** | Причина отмены возврата. Перечень и описание возможных значений: https://yookassa.ru/developers/payment-acceptance/after-the-payment/refunds#declined-refunds-cancellation-details-reason (enum: yoo_money_account_closed, insufficient_funds, general_decline, rejected_by_payee, rejected_by_timeout, payment_basket_id_not_found, payment_article_number_not_found, payment_tru_code_not_found, too_many_refunding_articles, some_articles_already_refunded) | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


