# Appendix 1: An algorithm selection map

Original companion notes. [Publisher contents, second edition](https://www.oreilly.com/library/view/programming-pearls-2nd/9780134498058/toc.html).

Use this original map as a prompt for selecting and testing an algorithm, not as a comprehensive catalog.

| Area | First option to consider | What can change the choice |
| --- | --- | --- |
| Sorting | A language's standard sort with an explicit key | Stable ties, streaming input, bounded integer keys, or data larger than RAM |
| Searching | A scan for one small query; a sorted index for many ordered queries | Frequent updates, need for ranges rather than equality, or unpredictable access costs |
| Sets | A hash set for membership, intersection or distinct values in memory | Dense bounded keys favor bitsets; ordered keys favor a sorted representation or tree |
| Strings | Start with built-in substring operations and normalized representation | Many queries on one corpus may justify an index; byte, character and token semantics differ |
| Vectors and matrices | Use library kernels with compatible dimensions and numeric types | Sparse structure, row/column storage, numerical stability and hardware support |
| Random objects | Use a well-documented sampling routine and make reproducibility explicit | Replacement, inclusion probabilities and security assumptions are different contracts |
| Numerical algorithms | Pick a tested routine with an error model; evaluate it against a known reference | Floating-point error, convergence, condition number and overflow can trump nominal speed |

## Work from the interface outward

Suppose a reporting job needs one hundred membership queries against 40 unsorted IDs. Linear scan is a simple baseline. Sort once and binary-search only if ordering or repeated searches pay for preprocessing; hash once if the workload uses equality and can afford overhead. If all IDs fit in 0–63 and stay in range, encode membership in one bitset and make the bound a checked premise rather than a hidden assumption. A different storage constraint may make another answer better without changing the called-for interface.

**Why / when:** Select by the cost of the complete lifecycle: construction, lookup, updates, storage, serialization and debugging. Benchmark with expected hit, miss, duplicate and key distributions before ranking interchangeable implementations.

## Check your understanding

Can you replace a sorted set used for range queries with a hash table just because membership is commonly constant time? **Answer:** Not without addressing the range contract; ordering is a required capability rather than an incidental cost.
