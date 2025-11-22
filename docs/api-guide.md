# API Development Guide

## Current Architecture

The TODO app currently runs as a WASM frontend with mock data. This guide shows how to add a real backend API.

## Adding Backend API

### 1. Update Dependencies

Add to `Cargo.toml`:

```toml
[dependencies]
# Existing dependencies...
axum = "0.7"
tower = "0.4"
tower-http = { version = "0.5", features = ["fs", "cors"] }
tokio = { version = "1.0", features = ["full", "macros"] }
serde_json = "1.0"
```

### 2. Create API Routes

Create `src/api/routes.rs`:

```rust
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, post, put, delete},
    Router,
};
use uuid::Uuid;
use crate::{models::*, services::TodoService};

pub fn create_routes(service: TodoService) -> Router {
    Router::new()
        .route("/api/todos", get(list_todos).post(create_todo))
        .route("/api/todos/:id", get(get_todo).put(update_todo).delete(delete_todo))
        .with_state(service)
}

// GET /api/todos
async fn list_todos(State(service): State<TodoService>) -> Result<Json<Vec<Todo>>, StatusCode> {
    match service.get_all().await {
        Ok(todos) => Ok(Json(todos)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// POST /api/todos
async fn create_todo(
    State(service): State<TodoService>,
    Json(payload): Json<CreateTodo>,
) -> Result<Json<Todo>, StatusCode> {
    match service.create(payload).await {
        Ok(todo) => Ok(Json(todo)),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

// GET /api/todos/:id
async fn get_todo(
    State(service): State<TodoService>,
    Path(id): Path<Uuid>,
) -> Result<Json<Todo>, StatusCode> {
    match service.get_by_id(id).await {
        Ok(Some(todo)) => Ok(Json(todo)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// PUT /api/todos/:id
async fn update_todo(
    State(service): State<TodoService>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateTodo>,
) -> Result<Json<Todo>, StatusCode> {
    match service.update(id, payload).await {
        Ok(Some(todo)) => Ok(Json(todo)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

// DELETE /api/todos/:id
async fn delete_todo(
    State(service): State<TodoService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    match service.delete(id).await {
        Ok(true) => Ok(StatusCode::NO_CONTENT),
        Ok(false) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
```

### 3. Add Missing Service Method

Add to `src/services/database.rs`:

```rust
impl TodoService {
    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Todo>, sqlx::Error> {
        let row = sqlx::query("SELECT * FROM todos WHERE id = $1")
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
}
```

### 4. Create Server Binary

Create `src/bin/server.rs`:

```rust
use axum::Router;
use sqlx::PgPool;
use std::net::SocketAddr;
use tower_http::{cors::CorsLayer, services::ServeDir};
use todo_dioxus_poc::{api::routes::create_routes, services::TodoService};

#[tokio::main]
async fn main() {
    // Initialize database
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://todouser:todopass@localhost:5432/todoapp".to_string());
    
    let pool = PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to database");
    
    let service = TodoService::new(pool);

    // Create router
    let app = Router::new()
        .merge(create_routes(service))
        .nest_service("/", ServeDir::new("dist"))
        .layer(CorsLayer::permissive());

    // Start server
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Server running on http://{}", addr);
    
    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}
```

### 5. Update Cargo.toml

Add binary configuration:

```toml
[[bin]]
name = "server"
path = "src/bin/server.rs"
```

## Frontend API Integration

### 1. Create API Client

Create `src/services/api_client.rs`:

```rust
use gloo_net::http::Request;
use uuid::Uuid;
use crate::models::*;

pub struct ApiClient {
    base_url: String,
}

impl ApiClient {
    pub fn new() -> Self {
        Self {
            base_url: "http://localhost:3000".to_string(),
        }
    }

    pub async fn get_todos(&self) -> Result<Vec<Todo>, gloo_net::Error> {
        let response = Request::get(&format!("{}/api/todos", self.base_url))
            .send()
            .await?;
        
        response.json().await
    }

    pub async fn create_todo(&self, todo: CreateTodo) -> Result<Todo, gloo_net::Error> {
        let response = Request::post(&format!("{}/api/todos", self.base_url))
            .json(&todo)?
            .send()
            .await?;
        
        response.json().await
    }

    pub async fn update_todo(&self, id: Uuid, todo: UpdateTodo) -> Result<Todo, gloo_net::Error> {
        let response = Request::put(&format!("{}/api/todos/{}", self.base_url, id))
            .json(&todo)?
            .send()
            .await?;
        
        response.json().await
    }

    pub async fn delete_todo(&self, id: Uuid) -> Result<(), gloo_net::Error> {
        Request::delete(&format!("{}/api/todos/{}", self.base_url, id))
            .send()
            .await?;
        
        Ok(())
    }
}
```

### 2. Update Frontend to Use API

Update `src/main.rs`:

```rust
use crate::services::api_client::ApiClient;

#[component]
fn App() -> Element {
    let mut todos = use_signal(Vec::<Todo>::new);
    let mut loading = use_signal(|| false);
    let api_client = use_memo(|| ApiClient::new());

    // Load todos from API
    use_effect(move || {
        spawn(async move {
            loading.set(true);
            match api_client.get_todos().await {
                Ok(todo_list) => todos.set(todo_list),
                Err(e) => {
                    web_sys::console::log_1(&format!("Error loading todos: {:?}", e).into());
                }
            }
            loading.set(false);
        });
    });

    let add_todo = move |new_todo: CreateTodo| {
        spawn(async move {
            match api_client.create_todo(new_todo).await {
                Ok(todo) => todos.with_mut(|list| list.insert(0, todo)),
                Err(e) => {
                    web_sys::console::log_1(&format!("Error creating todo: {:?}", e).into());
                }
            }
        });
    };

    // Similar updates for toggle_todo and delete_todo...
}
```

## Development Workflow

### 1. Start Backend Server
```bash
# Terminal 1: Start database
docker compose up -d postgres

# Run migrations
sqlx migrate run

# Start API server
cargo run --bin server
```

### 2. Start Frontend Development
```bash
# Terminal 2: Start frontend
dx serve --port 8080
```

### 3. Full-Stack Development
```bash
# Build frontend for production
dx build --release

# Copy dist to server static files
cp -r dist/* static/

# Run production server
cargo run --bin server --release
```

## API Testing

### Using curl

```bash
# Get all todos
curl http://localhost:3000/api/todos

# Create todo
curl -X POST http://localhost:3000/api/todos \
  -H "Content-Type: application/json" \
  -d '{"title": "Test Todo", "description": "Test description"}'

# Update todo
curl -X PUT http://localhost:3000/api/todos/{id} \
  -H "Content-Type: application/json" \
  -d '{"completed": true}'

# Delete todo
curl -X DELETE http://localhost:3000/api/todos/{id}
```

### Using JavaScript (Browser Console)

```javascript
// Get todos
fetch('/api/todos').then(r => r.json()).then(console.log);

// Create todo
fetch('/api/todos', {
  method: 'POST',
  headers: {'Content-Type': 'application/json'},
  body: JSON.stringify({title: 'New Todo', description: 'Description'})
}).then(r => r.json()).then(console.log);
```

## Error Handling

### Backend Error Types

Create `src/errors.rs`:

```rust
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Debug)]
pub enum ApiError {
    Database(sqlx::Error),
    NotFound,
    BadRequest(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            ApiError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database error"),
            ApiError::NotFound => (StatusCode::NOT_FOUND, "Resource not found"),
            ApiError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg.as_str()),
        };

        let body = Json(json!({
            "error": error_message,
        }));

        (status, body).into_response()
    }
}
```

### Frontend Error Handling

```rust
// In components
let mut error = use_signal(|| None::<String>);

// In API calls
match api_client.get_todos().await {
    Ok(todos) => {
        todos_signal.set(todos);
        error.set(None);
    }
    Err(e) => {
        error.set(Some(format!("Failed to load todos: {:?}", e)));
    }
}

// In JSX
if let Some(err) = error() {
    div { class: "error", "{err}" }
}
```

This guide provides a complete foundation for building a full-stack TODO application with Dioxus and Axum.
