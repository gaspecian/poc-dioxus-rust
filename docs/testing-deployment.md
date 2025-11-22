# Testing & Deployment Guide

## Testing Strategy

### 1. Unit Tests

#### Database Service Tests

Create `src/services/database.rs` (add to existing file):

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;

    async fn setup_test_db() -> PgPool {
        let database_url = std::env::var("TEST_DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://todouser:todopass@localhost:5432/todoapp_test".to_string());
        
        let pool = PgPool::connect(&database_url).await.unwrap();
        
        // Run migrations
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        
        pool
    }

    #[tokio::test]
    async fn test_create_todo() {
        let pool = setup_test_db().await;
        let service = TodoService::new(pool);

        let new_todo = CreateTodo {
            title: "Test Todo".to_string(),
            description: Some("Test Description".to_string()),
        };

        let result = service.create(new_todo).await;
        assert!(result.is_ok());

        let todo = result.unwrap();
        assert_eq!(todo.title, "Test Todo");
        assert_eq!(todo.description, Some("Test Description".to_string()));
        assert!(!todo.completed);
    }

    #[tokio::test]
    async fn test_get_all_todos() {
        let pool = setup_test_db().await;
        let service = TodoService::new(pool);

        // Create test data
        let new_todo = CreateTodo {
            title: "Test Todo".to_string(),
            description: None,
        };
        service.create(new_todo).await.unwrap();

        let todos = service.get_all().await.unwrap();
        assert!(!todos.is_empty());
    }

    #[tokio::test]
    async fn test_update_todo() {
        let pool = setup_test_db().await;
        let service = TodoService::new(pool);

        // Create todo
        let new_todo = CreateTodo {
            title: "Test Todo".to_string(),
            description: None,
        };
        let todo = service.create(new_todo).await.unwrap();

        // Update todo
        let update = UpdateTodo {
            title: Some("Updated Title".to_string()),
            description: None,
            completed: Some(true),
        };

        let updated = service.update(todo.id, update).await.unwrap().unwrap();
        assert_eq!(updated.title, "Updated Title");
        assert!(updated.completed);
    }

    #[tokio::test]
    async fn test_delete_todo() {
        let pool = setup_test_db().await;
        let service = TodoService::new(pool);

        // Create todo
        let new_todo = CreateTodo {
            title: "Test Todo".to_string(),
            description: None,
        };
        let todo = service.create(new_todo).await.unwrap();

        // Delete todo
        let deleted = service.delete(todo.id).await.unwrap();
        assert!(deleted);

        // Verify deletion
        let todos = service.get_all().await.unwrap();
        assert!(!todos.iter().any(|t| t.id == todo.id));
    }
}
```

#### Component Tests

Create `src/components/todo_item.rs` (add to existing file):

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::prelude::*;

    #[test]
    fn test_todo_item_renders() {
        let todo = Todo {
            id: uuid::Uuid::new_v4(),
            title: "Test Todo".to_string(),
            description: Some("Test Description".to_string()),
            completed: false,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        let mut dom = VirtualDom::new_with_props(
            TodoItem,
            TodoItemProps {
                todo: todo.clone(),
                on_toggle: EventHandler::leak(Box::new(|_| {})),
                on_delete: EventHandler::leak(Box::new(|_| {})),
            },
        );

        let _ = dom.rebuild();
        
        // Test that component renders without panicking
        // In a real app, you'd use a testing framework like dioxus-test
    }
}
```

### 2. Integration Tests

Create `tests/integration_test.rs`:

```rust
use sqlx::PgPool;
use todo_dioxus_poc::{models::*, services::TodoService};

#[tokio::test]
async fn test_full_crud_workflow() {
    let database_url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://todouser:todopass@localhost:5432/todoapp_test".to_string());
    
    let pool = PgPool::connect(&database_url).await.unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    
    let service = TodoService::new(pool);

    // Create
    let new_todo = CreateTodo {
        title: "Integration Test Todo".to_string(),
        description: Some("Full workflow test".to_string()),
    };
    let created = service.create(new_todo).await.unwrap();

    // Read
    let todos = service.get_all().await.unwrap();
    assert!(todos.iter().any(|t| t.id == created.id));

    // Update
    let update = UpdateTodo {
        title: None,
        description: None,
        completed: Some(true),
    };
    let updated = service.update(created.id, update).await.unwrap().unwrap();
    assert!(updated.completed);

    // Delete
    let deleted = service.delete(created.id).await.unwrap();
    assert!(deleted);

    // Verify deletion
    let todos_after = service.get_all().await.unwrap();
    assert!(!todos_after.iter().any(|t| t.id == created.id));
}
```

### 3. API Tests

Create `tests/api_test.rs`:

```rust
use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use serde_json::json;
use sqlx::PgPool;
use tower::ServiceExt;
use todo_dioxus_poc::{api::routes::create_routes, services::TodoService};

async fn setup_app() -> Router {
    let database_url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://todouser:todopass@localhost:5432/todoapp_test".to_string());
    
    let pool = PgPool::connect(&database_url).await.unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    
    let service = TodoService::new(pool);
    create_routes(service)
}

#[tokio::test]
async fn test_get_todos() {
    let app = setup_app().await;

    let response = app
        .oneshot(Request::builder().uri("/api/todos").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_create_todo() {
    let app = setup_app().await;

    let new_todo = json!({
        "title": "API Test Todo",
        "description": "Created via API test"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/todos")
                .header("content-type", "application/json")
                .body(Body::from(new_todo.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}
```

## Running Tests

### Setup Test Database

```bash
# Create test database
createdb todoapp_test

# Set environment variable
export TEST_DATABASE_URL="postgresql://todouser:todopass@localhost:5432/todoapp_test"
```

### Run Tests

```bash
# Run all tests
cargo test

# Run specific test module
cargo test database

# Run integration tests
cargo test --test integration_test

# Run with output
cargo test -- --nocapture

# Run tests in parallel
cargo test -- --test-threads=1
```

## Deployment

### 1. Docker Deployment

Create `Dockerfile`:

```dockerfile
# Build stage
FROM rust:1.75 as builder

WORKDIR /app
COPY . .

# Install wasm target and dx
RUN rustup target add wasm32-unknown-unknown
RUN cargo install dioxus-cli

# Build frontend
RUN dx build --release

# Build backend
RUN cargo build --release --bin server

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy built binaries and assets
COPY --from=builder /app/target/release/server /app/server
COPY --from=builder /app/dist /app/dist

EXPOSE 3000

CMD ["./server"]
```

Create `docker-compose.prod.yml`:

```yaml
services:
  postgres:
    image: postgres:15
    environment:
      POSTGRES_DB: todoapp
      POSTGRES_USER: todouser
      POSTGRES_PASSWORD: ${POSTGRES_PASSWORD}
    volumes:
      - postgres_data:/var/lib/postgresql/data
    restart: unless-stopped

  app:
    build: .
    ports:
      - "3000:3000"
    environment:
      DATABASE_URL: postgresql://todouser:${POSTGRES_PASSWORD}@postgres:5432/todoapp
    depends_on:
      - postgres
    restart: unless-stopped

volumes:
  postgres_data:
```

### 2. Build and Deploy

```bash
# Build production images
docker-compose -f docker-compose.prod.yml build

# Deploy
POSTGRES_PASSWORD=your_secure_password docker-compose -f docker-compose.prod.yml up -d

# Run migrations
docker-compose -f docker-compose.prod.yml exec app sqlx migrate run
```

### 3. Cloud Deployment (Railway/Fly.io)

#### Railway

Create `railway.toml`:

```toml
[build]
builder = "NIXPACKS"

[deploy]
startCommand = "./server"

[env]
PORT = "3000"
```

Deploy:

```bash
# Install Railway CLI
npm install -g @railway/cli

# Login and deploy
railway login
railway init
railway up
```

#### Fly.io

Create `fly.toml`:

```toml
app = "todo-dioxus-app"
primary_region = "iad"

[build]
  dockerfile = "Dockerfile"

[http_service]
  internal_port = 3000
  force_https = true
  auto_stop_machines = true
  auto_start_machines = true

[[services]]
  internal_port = 3000
  protocol = "tcp"

  [services.concurrency]
    hard_limit = 25
    soft_limit = 20

  [[services.ports]]
    handlers = ["http"]
    port = "80"

  [[services.ports]]
    handlers = ["tls", "http"]
    port = "443"
```

Deploy:

```bash
# Install Fly CLI
curl -L https://fly.io/install.sh | sh

# Deploy
fly launch
fly deploy
```

### 4. Environment Configuration

Create `.env.production`:

```env
DATABASE_URL=postgresql://user:password@host:5432/database
RUST_LOG=info
PORT=3000
```

### 5. Health Checks

Add to `src/api/routes.rs`:

```rust
async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now(),
        "version": env!("CARGO_PKG_VERSION")
    }))
}

pub fn create_routes(service: TodoService) -> Router {
    Router::new()
        .route("/health", get(health_check))
        // ... existing routes
}
```

### 6. Monitoring

Add logging middleware:

```rust
use tower_http::trace::TraceLayer;

let app = Router::new()
    .merge(create_routes(service))
    .layer(TraceLayer::new_for_http());
```

## Performance Optimization

### Database

```sql
-- Add indexes for common queries
CREATE INDEX idx_todos_completed ON todos(completed);
CREATE INDEX idx_todos_created_at ON todos(created_at DESC);
```

### Frontend

```rust
// Use memo for expensive computations
let filtered_todos = use_memo(move || {
    todos.read().iter()
        .filter(|todo| match filter() {
            FilterType::All => true,
            FilterType::Active => !todo.completed,
            FilterType::Completed => todo.completed,
        })
        .cloned()
        .collect::<Vec<_>>()
});

// Lazy loading for large lists
let visible_todos = use_memo(move || {
    filtered_todos()[..std::cmp::min(page_size(), filtered_todos().len())].to_vec()
});
```

### Backend

```rust
// Connection pooling
let pool = PgPoolOptions::new()
    .max_connections(20)
    .connect(&database_url)
    .await?;

// Batch operations
pub async fn create_many(&self, todos: Vec<CreateTodo>) -> Result<Vec<Todo>, sqlx::Error> {
    let mut tx = self.pool.begin().await?;
    let mut created_todos = Vec::new();
    
    for todo in todos {
        let created = sqlx::query_as!(
            Todo,
            "INSERT INTO todos (title, description) VALUES ($1, $2) RETURNING *",
            todo.title,
            todo.description
        )
        .fetch_one(&mut *tx)
        .await?;
        
        created_todos.push(created);
    }
    
    tx.commit().await?;
    Ok(created_todos)
}
```

This comprehensive guide covers testing, deployment, and optimization strategies for the TODO application.
