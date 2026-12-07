# Appendix 5: C++ interfaces for searching

Original companion notes. [Publisher contents, second edition](https://www.oreilly.com/library/view/programming-pearls-2nd/9780134498058/toc.html).

## Specify behavior before choosing the class

A reusable search component should make its key type, equality or ordering, duplicate policy, result lifetime and mutation rules explicit. Distinguish equality lookup from ordered queries such as “first key no smaller than x.” An owning index can prevent external mutation from invalidating its sorted invariant; a non-owning view needs a clear lifetime and precondition. Prefer familiar standard containers or algorithms when they satisfy the contract.

## Original example: a read-only integer membership index

This small C++17 class owns a sorted vector initialized only once. Membership requests have logarithmic comparison count and preserve no reference into the index. Duplicate elements do not change the membership answer; this version does not remove them. Pass in a moved vector when you do not need a copy.

~~~cpp
#include <algorithm>
#include <cassert>
#include <utility>
#include <vector>

class MembershipIndex {
    std::vector<int> keys_;
public:
    explicit MembershipIndex(std::vector<int> keys)
        : keys_(std::move(keys)) {
        std::sort(keys_.begin(), keys_.end());
    }
    bool contains(int key) const {
        return std::binary_search(keys_.begin(), keys_.end(), key);
    }
};

int main() {
    const MembershipIndex index({9, -2, 9, 4});
    assert(index.contains(-2));
    assert(index.contains(9));
    assert(!index.contains(3));
    assert(!MembershipIndex({}).contains(0));
}
~~~

Building costs O(n log n) comparisons and storage for the owned keys; each query costs O(log n) comparisons. A linear scan can win for small one-off inputs, and an ordered or hashed mutable container can better fit a workload with regular insertion. If generalizing to custom keys, construction and lookup must share the same strict weak ordering.

**Why / when:** Separate the search contract from representation during experimental swaps, but don't invent an abstraction that obscures one standard algorithm.

## Check your understanding

How would you add a floor or ceiling query without scanning the vector? **Answer:** A ceiling query uses lower_bound and checks for end. A floor query uses upper_bound and steps back only if the returned iterator is not begin.
