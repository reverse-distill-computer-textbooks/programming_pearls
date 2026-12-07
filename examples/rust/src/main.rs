//! Signed margins, first eligible index, and deterministic reservoir checks.
type Window = (i128, usize, usize);

fn better(a: Window, b: Window) -> bool {
    a.0 > b.0 || (a.0 == b.0 && (a.1, a.2) < (b.1, b.2))
}

fn best_window(margins: &[i64]) -> Window {
    let (mut prefix, mut minimum, mut start) = (0i128, 0i128, 0usize);
    let mut best = (0, 0, 0);
    for (i, &value) in margins.iter().enumerate() {
        prefix += i128::from(value);
        let stop = i + 1;
        let candidate = (prefix - minimum, start, stop);
        if better(candidate, best) {
            best = candidate;
        }
        if prefix < minimum {
            minimum = prefix;
            start = stop;
        }
    }
    best
}

fn lower_bound(days: &[i64], target: i64) -> usize {
    let (mut lo, mut hi) = (0, days.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if days[mid] < target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

fn sample_indices(n: usize, k: usize, draws: &[usize]) -> Result<Vec<usize>, &'static str> {
    if k > n || draws.len() != n - k {
        return Err("expected 0 <= k <= n and n-k draws");
    }
    let mut kept: Vec<_> = (0..k).collect();
    for (offset, &slot) in draws.iter().enumerate() {
        let i = k + offset;
        if slot > i {
            return Err("draw outside [0, i]");
        }
        if slot < k {
            kept[slot] = i;
        }
    }
    kept.sort_unstable();
    Ok(kept)
}

fn main() {
    println!("{:?}", best_window(&[0, 3, -2, 3, 0]));
    println!("{}", lower_bound(&[0, 1, 1, 5], 1));
    println!("{:?}", sample_indices(5, 2, &[1, 0, 4]).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn direct(trace: &[i64]) -> Window {
        let mut best = (0, 0, 0);
        for i in 0..=trace.len() {
            for j in i..=trace.len() {
                let sum: i128 = trace[i..j].iter().copied().map(i128::from).sum();
                if sum > best.0 {
                    // Starts/stops ascend, so first maximal sum wins.
                    best = (sum, i, j);
                }
            }
        }
        best
    }

    #[test]
    fn exhaustive_traces() {
        let mut windows = 0;
        let mut bounds = 0;
        for n in 0..=7 {
            for mut code in 0..3usize.pow(n) {
                let mut trace = Vec::new();
                for _ in 0..n {
                    trace.push([-2, 0, 3][code % 3]);
                    code /= 3;
                }
                assert_eq!(best_window(&trace), direct(&trace), "{trace:?}");
                windows += 1;
                trace.sort_unstable();
                for t in -3..5 {
                    let expected = trace.iter().position(|&x| x >= t).unwrap_or(trace.len());
                    assert_eq!(lower_bound(&trace, t), expected, "{trace:?}, {t}");
                    bounds += 1;
                }
            }
        }
        assert_eq!((windows, bounds), (3280, 26240));
        assert_eq!(best_window(&[i64::MAX, i64::MAX]).0, 2 * i128::from(i64::MAX));
        println!("{windows} windows; {bounds} lower bounds");
    }

    #[test]
    fn balanced_reservoir() {
        let mut groups = BTreeMap::new();
        for a in 0..3 {
            for b in 0..4 {
                for c in 0..5 {
                    *groups.entry(sample_indices(5, 2, &[a, b, c]).unwrap()).or_insert(0) += 1;
                }
            }
        }
        assert_eq!(groups.len(), 10);
        assert!(groups.values().all(|&count| count == 6));
        assert_eq!(sample_indices(3, 0, &[0, 1, 2]), Ok(vec![]));
        assert_eq!(sample_indices(3, 3, &[]), Ok(vec![0, 1, 2]));
        assert!(sample_indices(2, 1, &[2]).is_err());
        println!("60 reservoir draw paths");
    }
}
