//! Independent field files on the threads a study already asks for.

use std::thread;

use crate::Result;

/// Calls `work` once per item on at most `threads` threads, with the caller as
/// one of them. Returns the first error in item order.
pub(super) fn for_each<T: Sync>(
    threads: usize,
    items: &[T],
    work: impl Fn(&T) -> Result<()> + Sync,
) -> Result<()> {
    let work = &work;
    for group in items.chunks(threads.max(1)) {
        let Some((last, others)) = group.split_last() else {
            continue;
        };
        thread::scope(|scope| {
            let spawned: Vec<_> = others
                .iter()
                .map(|item| thread::Builder::new().spawn_scoped(scope, move || work(item)))
                .collect();
            let own = work(last);
            for handle in spawned {
                handle?.join().expect("field worker does not panic")?;
            }
            own
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;
    use std::sync::Mutex;

    #[test]
    fn visits_every_item_once_and_reports_the_first_error() {
        for threads in [1, 2, 3, 8] {
            let seen = Mutex::new(Vec::new());
            for_each(threads, &[0, 1, 2, 3, 4], |item| {
                seen.lock().unwrap().push(*item);
                Ok(())
            })
            .unwrap();
            let mut seen = seen.into_inner().unwrap();
            seen.sort_unstable();
            assert_eq!(seen, [0, 1, 2, 3, 4]);

            let error = for_each(threads, &[0, 1, 2], |item| match item {
                0 => Ok(()),
                _ => Err(Error::invalid(format!("item {item}"))),
            })
            .unwrap_err();
            assert_eq!(error.to_string(), "item 1");
        }
    }
}
