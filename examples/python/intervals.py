"""Find the maximum signed margin for a contiguous operating window."""
from collections.abc import Sequence
from itertools import product

# A triple is (margin, start, exclusive stop). Prefer the largest margin,
# then the earliest start, then the earliest stop. Empty (0,0,0) is legal.
Window = tuple[int, int, int]

def key(window: Window) -> tuple[int, int, int]:
    margin, start, stop = window
    return (-margin, start, stop)

def best_window(margins: Sequence[int]) -> Window:
    best: Window = (0, 0, 0)
    start = prefix = minimum = 0
    for stop, value in enumerate(margins, 1):
        prefix += value
        candidate = (prefix - minimum, start, stop)
        if key(candidate) < key(best):
            best = candidate
        if prefix < minimum:  # Preserve the earliest equal prefix.
            minimum, start = prefix, stop
    return best

def direct(margins: Sequence[int]) -> Window:
    return min(((sum(margins[i:j]), i, j)
                for i in range(len(margins) + 1)
                for j in range(i, len(margins) + 1)), key=key)

def lower_bound(days: Sequence[int], target: int) -> int:
    """First eligible day, or len(days); input must be sorted."""
    lo, hi = 0, len(days)
    while lo < hi:
        mid = lo + (hi - lo) // 2
        if days[mid] < target:
            lo = mid + 1
        else:
            hi = mid
    return lo

def sample_indices(n: int, k: int, draws: Sequence[int]) -> tuple[int, ...]:
    """Testable reservoir decisions driven by supplied draws, not an RNG."""
    if not 0 <= k <= n or len(draws) != n - k:
        raise ValueError("expected 0 <= k <= n and n-k draws")
    kept = list(range(k))
    for i, slot in enumerate(draws, k):
        if not 0 <= slot <= i:
            raise ValueError("draw outside [0, i]")
        if slot < k:
            kept[slot] = i
    return tuple(sorted(kept))

def test() -> None:
    from collections import Counter
    windows = bounds = 0
    for n in range(8):
        for trace in product((-2, 0, 3), repeat=n):
            assert best_window(trace) == direct(trace), trace
            windows += 1
            days = sorted(trace)
            for t in range(-3, 5):
                assert lower_bound(days, t) == next(
                    (j for j, value in enumerate(days) if value >= t), n)
                bounds += 1
    paths = list(product(range(3), range(4), range(5)))
    groups = Counter(sample_indices(5, 2, draws) for draws in paths)
    assert len(groups) == 10 and set(groups.values()) == {6}, groups
    assert sample_indices(3, 0, [0, 1, 2]) == ()
    assert sample_indices(3, 3, []) == (0, 1, 2)
    try:
        sample_indices(2, 1, [2])
    except ValueError:
        pass
    else:
        raise AssertionError("accepted an invalid draw")
    print(f"{windows} windows; {bounds} lower bounds; {len(paths)} reservoir draw paths")

if __name__ == "__main__":
    test()
