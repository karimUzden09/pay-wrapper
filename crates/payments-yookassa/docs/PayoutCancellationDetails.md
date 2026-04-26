# PayoutCancellationDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**party** | **Party** | Участник процесса выплаты, который принял решение об отмене транзакции. Перечень инициаторов отмены выплаты: для обычных выплат: https://yookassa.ru/developers/payouts/after-the-payout/declined-payouts#cancellation-details-party, для выплат в рамках Безопасной сделки: https://yookassa.ru/developers/solutions-for-platforms/safe-deal/integration/payouts#declined-payouts-cancellation-details-party. (enum: yoo_money, payout_network) | 
**reason** | **Reason** | Причина отмены выплаты. Перечень и описание возможных значений: для обычных выплат: https://yookassa.ru/developers/payouts/after-the-payout/declined-payouts#cancellation-details-reason, для выплат в рамках Безопасной сделки: https://yookassa.ru/developers/solutions-for-platforms/safe-deal/integration/payouts#declined-payouts-cancellation-details-reason. (enum: insufficient_funds, fraud_suspected, one_time_limit_exceeded, periodic_limit_exceeded, rejected_by_payee, general_decline, issuer_unavailable, recipient_not_found, recipient_check_failed, identification_required, self_employed_annual_limit_exceeded) | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


