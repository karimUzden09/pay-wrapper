# CreatePaymentRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**amount** | [**models::MonetaryAmount**](MonetaryAmount.md) | Payment amount. Sometimes YooMoney's partners charge additional commission from the users that is not included in this amount. The amount is specified with the currency code. It should match the currency of your subaccount (recipient.gateway_id) if you separate payment flows, or the currency of the account (shopId in the Merchant Profile) if you don't. | 
**description** | Option<**String**> | Описание транзакции (не более 128 символов), которое вы увидите в личном кабинете ЮKassa, а пользователь — при оплате. Например: «Оплата заказа № 72 для user@yoomoney.ru». | [optional]
**receipt** | Option<[**models::ReceiptData**](ReceiptData.md)> |  | [optional]
**recipient** | Option<[**models::Recipient**](Recipient.md)> |  | [optional]
**payment_token** | Option<**String**> | One-time payment token generated with Checkout.js: https://yookassa.ru/developers/payment-acceptance/integration-scenarios/checkout-js/basics or mobile SDK: https://yookassa.ru/developers/payment-acceptance/integration-scenarios/mobile-sdks/basics. | [optional]
**payment_method_id** | Option<**String**> | Saved payment method: https://yookassa.ru/developers/payment-acceptance/scenario-extensions/recurring-payments/basics's ID. | [optional]
**payment_method_data** | Option<[**models::CreatePaymentRequestPaymentMethodData**](CreatePaymentRequestPaymentMethodData.md)> |  | [optional]
**confirmation** | Option<[**models::CreatePaymentRequestConfirmation**](CreatePaymentRequestConfirmation.md)> |  | [optional]
**save_payment_method** | Option<**bool**> | Сохранение платежных данных для проведения автоплатежей: https://yookassa.ru/developers/payment-acceptance/scenario-extensions/recurring-payments/basics. Возможные значения: * true — сохранить способ оплаты (сохранить платежные данные); * false — провести платеж без сохранения способа оплаты. Доступно только после согласования с менеджером ЮKassa. | [optional][default to false]
**capture** | Option<**bool**> | Автоматический прием: https://yookassa.ru/developers/payment-acceptance/getting-started/payment-process#capture-true поступившего платежа. Возможные значения: * true — оплата списывается сразу (платеж в одну стадию); * false — оплата холдируется и списывается по вашему запросу (платеж в две стадии: https://yookassa.ru/developers/payment-acceptance/getting-started/payment-process#capture-and-cancel). По умолчанию false. | [optional][default to false]
**client_ip** | Option<**String**> | IPv4 или IPv6-адрес пользователя. Если не указан, используется IP-адрес TCP-подключения. | [optional]
**metadata** | Option<**std::collections::HashMap<String, String>**> | Любые дополнительные данные, которые нужны вам для работы (например, ваш внутренний идентификатор заказа). Передаются в виде набора пар «ключ-значение» и возвращаются в ответе от ЮKassa. Ограничения: максимум 16 ключей, имя ключа не больше 32 символов, значение ключа не больше 512 символов, тип данных — строка в формате UTF-8. | [optional]
**airline** | Option<[**models::Airline**](Airline.md)> | Object containing the data for selling airline tickets. Used only for bank card payments. | [optional]
**transfers** | Option<[**Vec<models::TransferDataPayment>**](TransferDataPayment.md)> | Information about money distribution: the amounts of transfers and the stores to be transferred to. Specified if you use Split payments: https://yookassa.ru/developers/solutions-for-platforms/split-payments/basics. | [optional]
**deal** | Option<[**models::PaymentDealInfo**](PaymentDealInfo.md)> | The deal within which the payment is being carried out. Specified if you use Safe deal: https://yookassa.ru/developers/solutions-for-platforms/safe-deal/basics. | [optional]
**merchant_customer_id** | Option<**String**> | The identifier of the customer in your system, such as email address or phone number. No more than 200 characters. Specified if you want to save a bank card and offer it for a recurring payment in the YooMoney payment widget: https://yookassa.ru/developers/payment-acceptance/integration-scenarios/widget/basics. | [optional]
**payment_order** | Option<[**models::PaymentOrderDataUtilities**](PaymentOrderDataUtilities.md)> |  | [optional]
**receiver** | Option<[**models::CreatePaymentRequestReceiver**](CreatePaymentRequestReceiver.md)> |  | [optional]
**statements** | Option<[**Vec<models::CreatePaymentRequestStatementsInner>**](CreatePaymentRequestStatementsInner.md)> | Data for sending statements. Required if you want the user to receive a statement after they make a payment. Only one type of statement is currently available: payment overview.  This is the information about a successful payment that YooMoney sends to the user's email address. An overview may be sent if the payment was made via bank cards, SberPay, or FPS. The option to send overviews is available for all integration scenarios: https://yookassa.ru/developers/payment-acceptance/getting-started/selecting-integration-scenario. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


