use sqlx::{Error, Row, mysql::MySqlPool, mysql::MySqlRow, Column, TypeInfo};

fn get_column_value_as_string(row: &MySqlRow, index: usize) -> String {
    let column = row.column(index);
    let type_name = column.type_info().name();

    match type_name {
        "BOOLEAN" | "TINYINT(1)" => row
            .try_get::<Option<bool>, _>(index)
            .ok()
            .flatten()
            .map(|v| v.to_string())
            .unwrap_or_default(),
        "TINYINT" | "SMALLINT" | "MEDIUMINT" | "INT" | "BIGINT" => row
            .try_get::<Option<i64>, _>(index)
            .ok()
            .flatten()
            .map(|v| v.to_string())
            .unwrap_or_default(),
        "TINYINT UNSIGNED" | "SMALLINT UNSIGNED" | "MEDIUMINT UNSIGNED" | "INT UNSIGNED" | "BIGINT UNSIGNED" => row
            .try_get::<Option<u64>, _>(index)
            .ok()
            .flatten()
            .map(|v| v.to_string())
            .unwrap_or_default(),
        "FLOAT" | "DOUBLE" => row
            .try_get::<Option<f64>, _>(index)
            .ok()
            .flatten()
            .map(|v| v.to_string())
            .unwrap_or_default(),
        "DECIMAL" => row
            .try_get::<Option<String>, _>(index)
            .ok()
            .flatten()
            .unwrap_or_default(),
        "DATE" => row
            .try_get::<Option<chrono::NaiveDate>, _>(index)
            .ok()
            .flatten()
            .map(|v| v.to_string())
            .unwrap_or_default(),
        "TIME" => row
            .try_get::<Option<chrono::NaiveTime>, _>(index)
            .ok()
            .flatten()
            .map(|v| v.to_string())
            .unwrap_or_default(),
        "DATETIME" | "TIMESTAMP" => row
            .try_get::<Option<chrono::NaiveDateTime>, _>(index)
            .ok()
            .flatten()
            .map(|v| v.to_string())
            .unwrap_or_default(),
        _ => row
            .try_get::<Option<String>, _>(index)
            .ok()
            .flatten()
            .unwrap_or_default(),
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

    pub async fn get_data(&self, table_name: &str) -> Result<Vec<Vec<String>>, Error> {
        let rows = sqlx::query(format!("SELECT * FROM {table_name} limit 50").as_str()).fetch_all(&self.pool).await?;

        let rows = rows
            .iter()
            .map(|row| {
                (0..row.len())
                    .map(|i| get_column_value_as_string(row, i))
                    .collect::<Vec<String>>()
            }).collect::<Vec<Vec<String>>>();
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
