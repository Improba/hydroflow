//! Schedule independent CLI studies without changing their numerical execution.

use super::Outcome;
use crate::discover::Loaded;
use std::sync::atomic::{AtomicUsize, Ordering};

pub fn ordered(cases: &[&Loaded], evaluate: impl Fn(&&Loaded) -> Outcome + Sync) -> Vec<Outcome> {
    let ids: Vec<_> = cases.iter().map(|item| item.case.id.as_str()).collect();
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    schedule(&ids, workers.min(4), |index| evaluate(&cases[index]))
}

fn family(id: &str) -> &str {
    id.strip_suffix("-invariants").unwrap_or(id)
}

fn schedule<T: Send>(ids: &[&str], workers: usize, evaluate: impl Fn(usize) -> T + Sync) -> Vec<T> {
    // A paired invariant and error check may share a thread-local trajectory.
    let mut start = 0;
    let groups: Vec<_> = ids
        .chunk_by(|a, b| family(a) == family(b))
        .map(|pair| {
            let from = start;
            start += pair.len();
            from..start
        })
        .collect();
    let next = AtomicUsize::new(0);
    let mut outcomes = std::thread::scope(|scope| {
        let worker = || {
            let mut rows = Vec::new();
            while let Some(range) = groups.get(next.fetch_add(1, Ordering::Relaxed)) {
                for index in range.clone() {
                    rows.push((index, evaluate(index)));
                }
            }
            rows
        };
        let pool: Vec<_> = (0..workers.min(groups.len()))
            .map(|_| scope.spawn(worker))
            .collect();
        pool.into_iter()
            .flat_map(|job| job.join().expect("smoke worker panicked"))
            .collect::<Vec<_>>()
    });
    outcomes.sort_unstable_by_key(|(index, _)| *index);
    outcomes.into_iter().map(|(_, row)| row).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_stay_together_and_every_outcome_keeps_its_slot() {
        let ids = ["a", "b", "b-invariants", "c", "d", "e", "e-invariants"];
        for workers in [1, 2, 4] {
            let rows = schedule(&ids, workers, |index| (index, std::thread::current().id()));
            assert_eq!(rows.len(), ids.len());
            assert!(rows.iter().enumerate().all(|(i, row)| i == row.0));
            assert_eq!(rows[1].1, rows[2].1);
            assert_eq!(rows[5].1, rows[6].1);
        }
        assert!(schedule(&[], 4, |_| ()).is_empty());
    }
}
