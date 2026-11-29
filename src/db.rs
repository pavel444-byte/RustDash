use crate::wire::{Error, Result};
use rusqlite::{Connection, TransactionBehavior};
use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::Semaphore;

#[derive(Clone)]
pub struct Database {
    pool: Arc<Mutex<Vec<Connection>>>,
    slots: Arc<Semaphore>,
}

impl Database {
    pub fn open(data: &Path, workers: usize) -> Result<Self> {
        std::fs::create_dir_all(data.join("accounts/keys"))?;
        std::fs::create_dir_all(data.join("levels/deleted"))?;
        std::fs::create_dir_all(data.join("logs"))?;
        let path = data.join("gdps.sqlite");
        let mut first = connect(&path)?;
        first.pragma_update(None, "journal_mode", "WAL")?;
        let transaction = first.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version =
            transaction.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))?;
        match version {
            0 => transaction.execute_batch(include_str!("../server/sqlite.sql"))?,
            1 => {}
            _ => {
                return Err(Error::Config(format!(
                    "unsupported SQLite schema version {version}"
                )));
            }
        }
        // Keep the upstream schema version readable by the optional PHP runtime.
        transaction.execute_batch(include_str!("native.sql"))?;
        transaction.commit()?;
        let mut pool = vec![first];
        for _ in 1..workers {
            pool.push(connect(&path)?);
        }
        Ok(Self {
            pool: Arc::new(Mutex::new(pool)),
            slots: Arc::new(Semaphore::new(workers)),
        })
    }

    pub async fn run<F, T>(&self, action: F) -> Result<T>
    where
        F: FnOnce(&mut Connection) -> Result<T> + Send + 'static,
        T: Send + 'static,
    {
        let slot = self
            .slots
            .clone()
            .acquire_owned()
            .await
            .map_err(|e| Error::Config(e.to_string()))?;
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            let _slot = slot;
            let mut worker = Worker {
                connection: pool.lock().unwrap().pop(),
                pool: pool.clone(),
            };
            action(
                worker
                    .connection
                    .as_mut()
                    .expect("semaphore and pool capacities agree"),
            )
        })
        .await
        .map_err(|e| Error::Config(e.to_string()))?
    }
}

struct Worker {
    connection: Option<Connection>,
    pool: Arc<Mutex<Vec<Connection>>>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        if let Some(db) = self.connection.take() {
            if !db.is_autocommit() {
                let _ = db.execute_batch("ROLLBACK");
            }
            self.pool.lock().unwrap().push(db);
        }
    }
}

fn connect(path: &Path) -> Result<Connection> {
    let db = Connection::open(path)?;
    db.busy_timeout(Duration::from_secs(5))?;
    db.execute_batch("PRAGMA synchronous=NORMAL; PRAGMA cache_size=-1024; PRAGMA journal_size_limit=4194304; PRAGMA foreign_keys=ON;")?;
    db.set_prepared_statement_cache_capacity(32);
    Ok(db)
}
