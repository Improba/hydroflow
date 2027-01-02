//! Values read from files verified once. A kept value only serves to show a list or to read on in an
//! archive already verified: every opening and every launch verifies again, and a failure forgets the
//! value before it answers.

use std::{
    fs,
    os::unix::fs::MetadataExt,
    path::Path,
    sync::{Mutex, MutexGuard, PoisonError},
};

/// The latest values, oldest first, each with the stamp of its file.
#[derive(Debug)]
pub struct Kept<K, V> {
    most: usize,
    values: Mutex<Vec<(K, [i64; 4], V)>>,
}

/// Changes with every write, even when the date of the file is put back.
fn stamp(path: &Path) -> Option<[i64; 4]> {
    let file = fs::symlink_metadata(path).ok()?;
    let (inode, size) = (file.ino().cast_signed(), file.size().cast_signed());
    Some([inode, size, file.ctime(), file.ctime_nsec()])
}

impl<K: Clone + Eq, V: Clone> Kept<K, V> {
    pub fn new(most: usize) -> Self {
        let values = Mutex::default();
        Self { most, values }
    }

    fn values(&self) -> MutexGuard<'_, Vec<(K, [i64; 4], V)>> {
        self.values.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn show<E>(
        &self,
        key: &K,
        path: &Path,
        verify: impl FnOnce() -> Result<V, E>,
    ) -> Result<V, E> {
        let now = stamp(path);
        let same = |(other, at, _): &&(K, _, V)| other == key && Some(*at) == now;
        if let Some((.., value)) = self.values().iter().find(same) {
            return Ok(value.clone());
        }
        self.forget(key);
        let value = verify()?;
        if let Some(now) = now {
            self.forget(key);
            let mut values = self.values();
            if values.len() == self.most {
                values.remove(0);
            }
            values.push((key.clone(), now, value.clone()));
        }
        Ok(value)
    }

    pub fn forget(&self, key: &K) {
        self.values().retain(|(other, ..)| other != key);
    }

    pub fn retain(&self, present: impl Fn(&K) -> bool) {
        self.values().retain(|(key, ..)| present(key));
    }
}

#[test]
fn it_forgets_what_left_or_failed_and_never_grows_past_its_limit() {
    let kept = Kept::new(3);
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let keys = || {
        kept.values()
            .iter()
            .map(|value| value.0)
            .collect::<Vec<_>>()
    };
    for key in 0..9 {
        assert_eq!(kept.show(&key, here, || Ok::<_, ()>(key)), Ok(key));
    }
    assert_eq!(keys(), [6, 7, 8]);
    kept.retain(|key: &i32| *key > 6);
    assert_eq!(kept.show(&7, here, || Err(())), Ok(7));
    assert_eq!(kept.show(&7, Path::new("changed"), || Err(())), Err(()));
    assert_eq!(keys(), [8]);
}
