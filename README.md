# Field Dispatch Lab

An 8–15 hour offline Rust starter for a small technician dispatch case. A deterministic earliest-feasible rule schedules six jobs using three technicians, fixed travel minutes, two existing bookings, one absence, and one spare part.

## Run offline

    cargo test --offline --locked
    cargo run --offline --locked
    cargo run --offline --locked -- fixtures/case.tsv

The CLI reads the checked-in case. The project uses only the Rust standard library; it makes no network calls and needs no service or key.

## Case and contract

fixtures/case.tsv is the compact CLI contract. fixtures/dataverse_v9_2_vendor_sample.json contains an illustrative OData envelope and synthetic records for msdyn_workorders, bookableresourcebookings, and msdyn_productinventories. CONTRACT.md separates documented Dataverse fields from synthetic case data and teaching-only keys. fixtures/expected.txt records the deterministic schedule.

The dispatch case includes three technicians, six work orders, one stock item, an absence, and existing bookings. All names, IDs, times, locations, and quantities are synthetic.

## Starter limits

Travel minutes are fixed by technician and job; the case does not route between successive locations. The scheduler uses file order, a single skill-free eligibility rule, integer minutes, and a single spare count. It does not call Dataverse or Field Service scheduling APIs. See ROADMAP.md for optimizer, adapter, and browser review work.

## License

MIT. See LICENSE.
