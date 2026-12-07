# Appendix 2: An original estimation quiz

Original companion notes. [Publisher contents, second edition](https://www.oreilly.com/library/view/programming-pearls-2nd/9780134498058/toc.html).

The following drills are independently written and use deliberately round inputs. They are not Bentley's quiz or its answers.

## Estimate, then verify units

Write each factor with units, multiply or divide so units cancel, and retain one or two significant figures until the end. State which costs overlap and which ones are serial. An estimate is a decision aid; record the uncertainty that might actually change the decision.

1. **Snapshot storage.** A monitoring tool keeps 50,000 rows each minute for 30 minutes. Raw row storage is 24 bytes, ignoring indexes and allocator overhead. Is a decimal 32 MB budget enough?
2. **Build selection.** A one-time lookup index takes 0.45 seconds to build, makes each query 15 microseconds, and the no-index path needs 60 microseconds per query. Ignore allocation and cache effects. At approximately how many queries do the options break even?
3. **Queue size.** A workstation processes 200 thumbnails each second, with steady-state elapsed time of 0.05 seconds per thumbnail averaged over all work. What is its expected number in the whole pipeline?
4. **Graceful capacity choice.** A cache uses roughly 180 MB for 100,000 records at today's median payload. Four workloads have substantially different payload sizes. What should you request before choosing a 200 MB limit?

## Answer sketches

1. 50,000 × 30 × 24 = 36,000,000 bytes, or 36 decimal MB. It already exceeds 32 MB without overhead.
2. Savings per query are 45 microseconds, so 0.45 seconds divided by 45 microseconds ≈ 10,000 queries. Treat a near-tie as a reason to measure.
3. Under stable flow, average concurrency is throughput × average elapsed time = 10. It is not the peak capacity needed.
4. Get high-percentile sizes, occupancy estimates and allocator/runtime overhead under representative mixes. Define eviction and what happens near the limit.

**Why / when:** Estimate before choosing an architecture, then measure the factors whose real values can reverse the decision.
