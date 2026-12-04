//! Nearest-rank p50/p90 — L-PCTL.
//! idx(p) = floor((n - 1) * p); valor = sorted[idx].

use crate::types::report::PercentileGroupDto;

pub fn nearest_rank(sorted_asc: &[i64], p: f64) -> Option<i64> {
    let n = sorted_asc.len();
    if n == 0 {
        return None;
    }
    let idx = ((n - 1) as f64 * p).floor() as usize;
    Some(sorted_asc[idx.min(n - 1)])
}

pub fn group_from_samples(mut samples: Vec<i64>) -> PercentileGroupDto {
    samples.sort_unstable();
    let n = samples.len() as u64;
    if n == 0 {
        return PercentileGroupDto {
            n: 0,
            p50_ms: None,
            p90_ms: None,
        };
    }
    PercentileGroupDto {
        n,
        p50_ms: nearest_rank(&samples, 0.5),
        p90_ms: nearest_rank(&samples, 0.9),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn n1() {
        assert_eq!(nearest_rank(&[10], 0.5), Some(10));
        assert_eq!(nearest_rank(&[10], 0.9), Some(10));
    }

    #[test]
    fn n_even() {
        // n=4 → idx(0.5)=floor(1.5)=1; idx(0.9)=floor(2.7)=2
        let s = [1, 2, 3, 4];
        assert_eq!(nearest_rank(&s, 0.5), Some(2));
        assert_eq!(nearest_rank(&s, 0.9), Some(3));
    }

    #[test]
    fn n_odd() {
        // n=5 → idx(0.5)=floor(2.0)=2; idx(0.9)=floor(3.6)=3
        let s = [10, 20, 30, 40, 50];
        assert_eq!(nearest_rank(&s, 0.5), Some(30));
        assert_eq!(nearest_rank(&s, 0.9), Some(40));
    }

    #[test]
    fn empty() {
        assert_eq!(nearest_rank(&[], 0.5), None);
        let g = group_from_samples(vec![]);
        assert_eq!(g.n, 0);
        assert!(g.p50_ms.is_none());
    }
}
