use crate::ApiError;
use hydroflow_app::{Application, RunListing};
use redb::{Database, ReadableTable, TableDefinition};

const RUNS: TableDefinition<&str, &[u8]> = TableDefinition::new("runs");
pub(crate) struct Index(Database);
fn failure<T>(_: T) -> ApiError {
    ApiError::internal()
}

impl Index {
    pub fn open(app: &Application) -> Result<Self, ApiError> {
        let path = app.root().join(".index.redb");
        if path.is_symlink() {
            return Err(ApiError::internal());
        }
        let index = Self(Database::create(path).map_err(failure)?);
        index.refresh(app)?;
        Ok(index)
    }

    /// Reconcile under the write lock so an older snapshot cannot replace a newer one.
    /// This also picks up CLI runs and removed archives without a server notification.
    pub fn refresh(&self, app: &Application) -> Result<RunListing, ApiError> {
        let tx = self.0.begin_write().map_err(failure)?;
        let mut listing = app.list()?;
        let records = std::mem::take(&mut listing.runs);
        let mut current = Vec::with_capacity(records.len());
        {
            let mut table = tx.open_table(RUNS).map_err(failure)?;
            let wanted = records
                .iter()
                .map(|r| r.run_id.as_str())
                .collect::<std::collections::BTreeSet<_>>();
            table
                .retain(|key, _| wanted.contains(key))
                .map_err(failure)?;
            for run in records {
                let key = run.run_id.as_str();
                let bytes = serde_json::to_vec(&run).map_err(failure)?;
                let changed = table
                    .get(key)
                    .map_err(failure)?
                    .is_none_or(|old| old.value() != bytes);
                if changed {
                    table.insert(key, bytes.as_slice()).map_err(failure)?;
                    current.push(run);
                } else {
                    let stored = table
                        .get(key)
                        .map_err(failure)?
                        .ok_or_else(ApiError::internal)?;
                    current.push(serde_json::from_slice(stored.value()).map_err(failure)?);
                }
            }
        }
        tx.commit().map_err(failure)?;
        listing.runs = current;
        Ok(listing)
    }
}
