# Appendix 4: A code-tuning decision checklist

Original companion notes. [Publisher contents, second edition](https://www.oreilly.com/library/view/programming-pearls-2nd/9780134498058/toc.html).

Measure a reproducible baseline and name the hot path first. Apply one change at a time, compare equivalent outputs and look beyond a single fastest run. Controls such as comparable workloads, compiler settings and warm-up matter more than naming the trick.

## Trade storage for less work

A cache can avoid recomputing an expensive, stable result. Bound it, measure hit rate, and decide how invalidation or versioning works. Extra bytes may increase memory pressure enough to forfeit the expected win.

## Trade repeated work for smaller state

Store a value derived from another field only if computing it is cheaper than transporting or retaining it. A packed layout can shrink working set but add decoding work and complicate updates. Report both throughput and peak memory.

## Loops

Hoist an invariant calculation only when aliasing and side-effect rules make it invariant. Prefer contiguous traversal when the underlying layout makes it useful. Unrolling can reduce control overhead and expose independent work, but it can increase code size and register pressure; compare optimized builds.

## Conditions and logic

Put the cheap, frequent discriminator where it helps without changing the result or skipping a required side effect. Don't routinely turn conditionals into arithmetic: the branch may be predictable, and an expression that evaluates both alternatives can do more work.

## Procedure boundaries

Inlining can expose constants and remove call overhead; it can also inflate machine code. A profiler report that attributes time to a function does not by itself distinguish the call cost from the work in its body. Avoid scattering policy across callers to save a largely irrelevant call.

## Expressions

Simplifying a repeated expression can reduce work, but integer overflow rules, rounding, evaluation order and observable exceptions constrain equivalence. For floating-point reductions, compare error as well as elapsed time before replacing a carefully ordered operation.

**Why / when:** Keep a tuning change only if it reliably improves a metric that matters without breaking requirements or making the implementation needlessly hard to maintain.

## Check your understanding

You cut a function's runtime by 50%, and that function was 4% of overall execution time. What improvement can that change alone predict under the same workload? **Answer:** About 2% of original elapsed time. Check the larger system if that is not enough.
