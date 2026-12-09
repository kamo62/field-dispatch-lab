# Roadmap (8–15 hour starter)

Grow the earliest-feasible case into a reviewable dispatch recommendation without implying that the starter is a production scheduling optimizer.

1. Add skills, territories, shifts, booking states, and multiple time windows. Acceptance: ineligible resources are never assigned, active bookings and absences do not overlap, and unscheduled jobs include a reason.
2. Replace first-fit assignment with a global optimizer using this starter objective: maximize scheduled jobs, then minimize finish delay and total fixed travel. Acceptance: the result matches exhaustive enumeration on the small case, preserves bookings and absences, respects the spare count, and uses a stable tie-break.
3. Replace per-job fixed travel with a directed location matrix and sequence-dependent travel. Acceptance: each route's travel and service intervals are non-overlapping and the calculated arrival respects each job window.
4. Add stock reservations and alternative depots. Acceptance: a one-unit spare cannot be promised twice, existing reservations remain fixed, and a missing part is reported.
5. Add a read-only Dataverse v9.2 adapter with metadata-driven field and lookup validation. Acceptance: recorded HTTP fixtures cover the three requested entity sets and changed/missing metadata returns a clear compatibility error without live credentials.
6. Add a browser review and approval flow. Acceptance: a dispatcher can compare the proposed route with existing bookings, inspect travel assumptions, and approve or reject without silently changing source bookings.

These checks are future work and are not implemented by this starter.
