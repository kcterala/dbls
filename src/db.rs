use sqlx::{mysql::MySqlPool, Error, Row};

pub struct Database {
    pool: MySqlPool,
}

impl Database {
    pub async fn connect(url: &str) -> Result<Self, Error> {
        let pool = MySqlPool::connect(url).await?;
        Ok(Self { pool })
    }

    pub async fn get_tables(&self) -> Result<Vec<String>, Error> {
        let rows = sqlx::query("SHOW TABLES")
            .fetch_all(&self.pool)
            .await?;

        let tables: Vec<String> = rows
            .iter()
            .map(|row| {
                let bytes: Vec<u8> = row.get(0);
                String::from_utf8_lossy(&bytes).to_string()
            })
            .collect();

        Ok(tables)
    }
}
