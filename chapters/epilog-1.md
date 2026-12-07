# Epilog to the first edition: keep a design notebook

Original companion notes. [Publisher contents, second edition](https://www.oreilly.com/library/view/programming-pearls-2nd/9780134498058/toc.html).

This is an independent wrap-up exercise, not a recap of the epilog text or interview.

## Make one solution explainable to someone else

At the end of a small programming project, create a one-page record: the exact problem, the assumptions you considered necessary, the invariants that make the program correct, and one alternative you rejected. Include the counterexample that most improved your design. The document should let a reader choose whether your approach fits their own workload, not just reproduce your latest implementation.

Take a classroom attendance reader as an example. If the identifiers are dense and bounded, a byte array might represent presence cleanly. If identifiers come from several partners and are usually sparse, a set avoids paying for holes. Record that divergence as an assumption, then identify the experiment that would invalidate it. A surprise scale change is a reason to reconsider the representation, not to double down on a clever implementation.

## Build a five-minute migration check

Select the smallest inputs that distinguish real requirements: empty input, one record, duplicate IDs, an extreme valid ID and a missing or invalid field. Record the expected outcome and what produced that expectation. Keep tests of intentional compatibility separate from tests that freeze accidental behavior. For an app with hardware or platform dependencies, save the environment and note that a passing test there is not a guarantee elsewhere.

**Why / when:** Capture reasoning while the tradeoffs are fresh, especially if the program depends on a seemingly obvious bound or data shape.

## Check your understanding

Your successor asks why a simple set is used instead of a faster packed array. What evidence should the notebook offer? **Answer:** A statement of ID range, expected occupancy and supported operations, plus measurements or a calculation showing when the array might become worthwhile.
