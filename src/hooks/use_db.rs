use crate::{structs::db::Db, types::Error};

pub fn use_db() -> Result<Db, Error> {
        Db::open()
}