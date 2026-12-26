use std::sync::Mutex;

use crate::types::Error;

pub struct Db {
        connection: Mutex<rusqlite::Connection>
}

impl Db {
        pub fn open() -> Result<Self, Error> {
                let path = std::env::var("FOXTAIL_DB").unwrap_or_else(|_| "foxtail.db".to_string());
                let connection = rusqlite::Connection::open(path)?;
                Ok(Self { connection: Mutex::new(connection) })
        }

        pub fn execute(&self, sql: &str, params: &[&dyn rusqlite::ToSql]) -> Result<usize, Error> {
                let connection = self.connection.lock().unwrap();
                Ok(connection.execute(sql, params)?)
        }

        pub fn execute_batch(&self, sql: &str) -> Result<(), Error> {
                let connection = self.connection.lock().unwrap();
                connection.execute_batch(sql)?;
                Ok(())
        }

        pub fn query<T>(
                &self,
                sql: &str,
                params: &[&dyn rusqlite::ToSql],
                map: impl Fn(&rusqlite::Row) -> Result<T, Error>,
        ) -> Result<Vec<T>, Error> {
                let connection = self.connection.lock().unwrap();
                let mut statement = connection.prepare(sql)?;
                let mut rows = statement.query(params)?;
                let mut out = Vec::new();
                while let Some(row) = rows.next()? {
                        out.push(map(row)?);
                }
                Ok(out)
        }
}