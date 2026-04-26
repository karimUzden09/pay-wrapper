# MarkCodeInfo

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**mark_code_raw** | Option<**String**> | Код товара в том виде, в котором он был прочитан сканером (тег в 54 ФЗ — 2000). Нужно передавать, если используете онлайн-кассу Orange Data. Пример: 010460406000590021N4N57RTCBUZTQ\\u001d2403054002410161218\\u001d1424010191ffd0\\u001g92tIAF/YVpU4roQS3M/m4z78yFq0nc/WsSmLeX6QkF/YVWwy5IMYAeiQ91Xa2m/fFSJcOkb2N+uUUtfr4n0mOX0Q== | [optional]
**unknown** | Option<**String**> | Нераспознанный код товара (тег в 54 ФЗ — 1300). | [optional]
**ean_8** | Option<**String**> | Код товара в формате EAN-8 (тег в 54 ФЗ — 1301). | [optional]
**ean_13** | Option<**String**> | Код товара в формате EAN-13 (тег в 54 ФЗ — 1302). | [optional]
**itf_14** | Option<**String**> | Код товара в формате ITF-14 (тег в 54 ФЗ — 1303). | [optional]
**gs_10** | Option<**String**> | Код товара в формате GS1.0 (тег в 54 ФЗ — 1304). Можно передавать, если используете онлайн-кассу Orange Data, aQsi, Кит Инвест, АТОЛ Онлайн. | [optional]
**gs_1m** | Option<**String**> | Код товара в формате GS1.M (тег в 54 ФЗ — 1305). | [optional]
**short** | Option<**String**> | Код товара в формате короткого кода маркировки (тег в 54 ФЗ — 1306). | [optional]
**fur** | Option<**String**> | Контрольно-идентификационный знак мехового изделия (тег в 54 ФЗ — 1307). | [optional]
**egais_20** | Option<**String**> | Код товара в формате ЕГАИС-2.0 (тег в 54 ФЗ — 1308). | [optional]
**egais_30** | Option<**String**> | Код товара в формате ЕГАИС-3.0 (тег в 54 ФЗ — 1309). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


