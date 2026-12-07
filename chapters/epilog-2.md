# Epilog to the second edition: revisit an old decision

Original companion notes. [Publisher contents, second edition](https://www.oreilly.com/library/view/programming-pearls-2nd/9780134498058/toc.html).

This independent companion activity is not a recap of Bentley's epilog. The edition facts below come separately from the author's preface.

## Treat a rewrite as a new experiment

A design can be right in two senses: its outputs are correct under a stated contract, and the chosen implementation is a good fit for today's constraints. The former can survive for decades while the latter changes after a compiler upgrade or workload shift. Separate a change in the problem from a change in the toolchain, resource budget or data distribution.

Choose one exercise you completed earlier and reconstruct what made its chosen data structure attractive. Retest it with a noticeably different workload, such as low versus high duplicate frequency. Compare its memory and time against an idiomatic standard-library alternative on identical inputs. Keep the reference outputs and run settings so a future reader can repeat the decision. If the simpler implementation is now adequate, complexity has lost its purpose.

## Verified edition context

In his [preface to the second edition](https://api.pageplace.de/preview/DT0400.9780134498027_A26843682/preview-9780134498027_A26843682.pdf#page=8), Bentley describes turning a first-edition binary-search implementation section into the second edition's Column 5, and splitting old Column 11 into second-edition Columns 12 and 13. The full spelling-checker case study from old Column 13 was dropped, while the author points to §13.8 for its surviving core. Second-edition Column 15 introduced a dedicated string-programming column. These statements do not establish a full list of deleted sections or imply an independently verified explanation for every editorial change.

**Why / when:** Revisit inherited optimizations after a platform, workload or correctness contract changes. Retain the tests that encode the enduring behavior.

## Check your understanding

A library version is as fast as your hand-written sort on mature workloads and simpler to review. Must you keep the old sort because it was once faster? **Answer:** No. Confirm equivalent semantics, representative measurements and acceptable dependency constraints, then choose the lower maintenance cost.
