use sqlx::{Error, Row, mysql::MySqlPool};

#[derive(Clone)]
pub struct CellValue {
    pub value: String,
    pub is_null: bool,
}

impl CellValue {
    pub fn null() -> Self {
        Self { value: "NULL".to_string(), is_null: true }
    }

    pub fn from_option(opt: Option<String>) -> Self {
        match opt {
            Some(v) => Self { value: v, is_null: false },
            None => Self::null(),
        }
    }
}

pub struct Database {
    pool: MySqlPool,
}

impl Database {
    pub async fn connect(url: &str) -> Result<Self, Error> {
        let pool = MySqlPool::connect(url).await?;
        Ok(Self { pool })
    }

    pub async fn get_tables(&self) -> Result<Vec<String>, Error> {
        let rows = sqlx::query("SHOW TABLES").fetch_all(&self.pool).await?;

        let tables: Vec<String> = rows
            .iter()
            .map(|row| {
                let bytes: Vec<u8> = row.get(0);
                String::from_utf8_lossy(&bytes).to_string()
            })
            .collect();

        Ok(tables)
    }

    pub async fn get_data(&self, table_name: &str) -> Result<Vec<Vec<CellValue>>, Error> {
        let columns = self.get_columns(table_name).await?;
        let select_cols = columns
            .iter()
            .map(|c| format!("CAST(`{c}` AS CHAR) AS `{c}`"))
            .collect::<Vec<_>>()
            .join(", ");

        let query = format!("SELECT {select_cols} FROM `{table_name}` LIMIT 50");
        let rows = sqlx::query(&query).fetch_all(&self.pool).await?;

        let rows = rows
            .iter()
            .map(|row| {
                (0..row.len())
                    .map(|i| CellValue::from_option(row.get::<Option<String>, _>(i)))
                    .collect::<Vec<CellValue>>()
            })
            .collect::<Vec<Vec<CellValue>>>();
        Ok(rows)
    }

    pub async fn get_columns(&self, table_name: &str) -> Result<Vec<String>, Error> {
        let rows = sqlx::query(format!("DESCRIBE {table_name}").as_str()).fetch_all(&self.pool).await?;
        
        let columns = rows
            .iter()
            .map(|row| {
                row.get::<String, _>("Field")
            })
            .collect();

        Ok(columns)
    }
}
