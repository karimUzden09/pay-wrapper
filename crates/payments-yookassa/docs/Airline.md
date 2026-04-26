# Airline

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ticket_number** | Option<**String**> | Unique ticket number. If you already know the ticket number during payment creation, ticket_number is a required parameter. If you don't, specify booking_reference instead of ticket_number. | [optional]
**booking_reference** | Option<**String**> | Booking reference number, required if ticket_number is not specified. | [optional]
**passengers** | Option<[**Vec<models::AirlinePassenger>**](AirlinePassenger.md)> | List of passengers. | [optional]
**legs** | Option<[**Vec<models::AirlineLeg>**](AirlineLeg.md)> | List of flight legs. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


