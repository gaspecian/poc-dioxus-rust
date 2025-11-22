use sqlx::{PgPool, Row};
use uuid::Uuid;
use crate::models::{Todo, CreateTodo, UpdateTodo};

#[derive(Clone)]
pub struct TodoService {
    pool: PgPool,
}

impl PartialEq for TodoService {
    fn eq(&self, _other: &Self) -> bool {
        // For component props comparison, we'll consider all TodoService instances equal
        // since they represent the same logical service
        true
    }
}

impl TodoService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_all(&self) -> Result<Vec<Todo>, sqlx::Error> {
        let rows = sqlx::query("SELECT * FROM todos ORDER BY created_at DESC")
            .fetch_all(&self.pool)
            .await?;

        let todos = rows.into_iter().map(|row| Todo {
            id: row.get("id"),
            title: row.get("title"),
            description: row.get("description"),
            completed: row.get("completed"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }).collect();

        Ok(todos)
    }

    pub async fn create(&self, todo: CreateTodo) -> Result<Todo, sqlx::Error> {
        let row = sqlx::query(
            "INSERT INTO todos (title, description) VALUES ($1, $2) RETURNING *"
        )
        .bind(&todo.title)
        .bind(&todo.description)
        .fetch_one(&self.pool)
        .await?;

        Ok(Todo {
            id: row.get("id"),
            title: row.get("title"),
            description: row.get("description"),
            completed: row.get("completed"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }

    pub async fn update(&self, id: Uuid, todo: UpdateTodo) -> Result<Option<Todo>, sqlx::Error> {
        // Simple approach: update all fields that are provided
        let row = sqlx::query(
            "UPDATE todos SET 
             title = COALESCE($1, title),
             description = COALESCE($2, description),
             completed = COALESCE($3, completed),
             updated_at = NOW()
             WHERE id = $4 
             RETURNING *"
        )
        .bind(&todo.title)
        .bind(&todo.description)
        .bind(&todo.completed)
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(Some(Todo {
                id: row.get("id"),
                title: row.get("title"),
                description: row.get("description"),
                completed: row.get("completed"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            })),
            None => Ok(None),
        }
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM todos WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}
