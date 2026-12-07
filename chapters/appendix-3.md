# Appendix 3: Model cost before tuning

Original companion notes. [Publisher contents, second edition](https://www.oreilly.com/library/view/programming-pearls-2nd/9780134498058/toc.html).

## Separate counting from calibration

Model one execution as a setup cost plus repeated costs: T(n) ≈ T_setup + n × t_step when per-item behavior is stable. State what the model ignores, including cache transitions, allocator behavior, concurrent activity and I/O overlap. An algorithmic cost model predicts how work scales; a machine calibration estimates how much a unit of that work costs under stated conditions. Neither replaces the other. If different operations have materially different costs, account for them separately instead of treating one instruction, one comparison and one memory load as interchangeable.

## Track peak retained bytes, not item payload only

A million 16-byte objects contain 16 decimal MB of payload. Suppose the implementation also retains 8 MB of indexing and 8 MB of object representation overhead: 32 MB steady state. If construction temporarily retains another full set of payloads, the peak rises to at least 48 MB. Add thread stacks, temporary buffers, loaded code and other process state if you're sizing the environment rather than only a data structure. An observed process metric such as resident memory is not itself a precise attribution to one structure.

## A break-even calculation

Compare a stream scan requiring one 0.6 ms pass per query with building a 12 ms index followed by 0.06 ms queries. The index wins on this time model for q > 12/(0.60−0.06), so the first winning integer is 23. Both numbers can shift with input sizes and cache warm-up. Build once and run realistic batches when testing the estimate; don't automatically repeat the build for every timed query.

**Why / when:** A cost model helps decide what to measure and which design could win. Recalibrate whenever a workload crosses a cache, concurrency, storage or memory-budget boundary.

## Check your understanding

What if creating the index retains enough temporary data to exceed the job's hard limit? **Answer:** The favorable query-time break-even no longer makes this configuration feasible; consider a smaller, streamed or on-disk index or accept the scan.
