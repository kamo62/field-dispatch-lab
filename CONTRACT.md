# Vendor contract and fixture boundary

## Contract coverage

The sample targets the Dataverse Web API v9.2 route family. The [Dataverse Web API overview](https://learn.microsoft.com/en-us/power-apps/developer/data-platform/webapi/overview) documents the versioned API. Microsoft entity references document the [msdyn_workorder](https://learn.microsoft.com/en-us/dynamics365/field-service/developer/reference/entities/msdyn_workorder), [bookableresourcebooking](https://learn.microsoft.com/en-us/dynamics365/developer/reference/entities/bookableresourcebooking), [bookableresource](https://learn.microsoft.com/en-us/dynamics365/developer/reference/entities/bookableresource), and [msdyn_productinventory](https://learn.microsoft.com/en-us/dynamics365/field-service/developer/reference/entities/msdyn_productinventory) tables.

The sample demonstrates entity sets msdyn_workorders, bookableresourcebookings, and msdyn_productinventories; primary IDs and names; booking starttime, endtime, resource; and inventory msdyn_qtyavailable, msdyn_product, and msdyn_warehouse. Lookup navigation and serialized lookup-value properties can vary with the organization metadata, so a real adapter must inspect $metadata.

## Exact documented versus illustrative

The table field names and entity set names above are documented vendor contract. The outer fixture envelope, values, route examples, fixed travel times, technician availability, absence, job windows, part demand, and schedule decisions are synthetic or illustrative. The CLI's case.tsv grammar is local lab data, not an OData response. Any case-only keys are not Dataverse attributes.

The sample never authenticates or sends requests. No tenant, URL, user, secret, or service configuration is required.
