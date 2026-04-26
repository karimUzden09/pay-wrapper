# PaymentCancellationDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**party** | **Party** | The participant of the payment process that made the decision to cancel the payment. Possible values are yoo_money, payment_network, and merchant. More about initiators of payment cancelation: https://yookassa.ru/developers/payment-acceptance/after-the-payment/declined-payments#cancellation-details-party (enum: yoo_money, payment_network, merchant) | 
**reason** | **Reason** | Reason behind the cancelation. The list and descriptions of possible values: https://yookassa.ru/developers/payment-acceptance/after-the-payment/declined-payments#cancellation-details-reason (enum: 3d_secure_failed, call_issuer, card_expired, payment_method_limit_exceeded, payment_method_restricted, country_forbidden, general_decline, fraud_suspected, identification_required, insufficient_funds, invalid_card_number, invalid_csc, issuer_unavailable, canceled_by_merchant, permission_revoked, internal_timeout, expired_on_confirmation, expired_on_capture, unsupported_mobile_operator, deal_expired) | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


