# TODO App - Project Guide

## How It Works

### Architecture Overview

The TODO app follows a clean architecture pattern with clear separation of concerns:

```
Frontend (Dioxus WASM) ←→ Backend (PostgreSQL + SQLx)
```

### Core Components

#### 1. **Data Layer** (`src/models/`)
- `Todo`: Main data structure
- `CreateTodo`: Input for new todos
- `UpdateTodo`: Input for updates

#### 2. **Service Layer** (`src/services/`)
- `TodoService`: Database operations (CRUD)
- Connection pooling with PostgreSQL

#### 3. **UI Layer** (`src/components/`)
- `TodoItem`: Individual todo display
- `TodoForm`: Add new todos
- Reactive state management with Dioxus signals

#### 4. **Database Layer**
- PostgreSQL with UUID primary keys
- SQLx for type-safe queries
- Migration-based schema management

### Data Flow

1. **User Action** → UI Component
2. **Component** → Service Layer
3. **Service** → Database Query
4. **Database** → Response
5. **Service** → Component State Update
6. **State** → UI Re-render

## Project Structure

```
src/
├── main.rs              # App entry point & routing
├── models/
│   ├── mod.rs          # Module exports
│   └── todo.rs         # Data structures
├── services/
│   ├── mod.rs          # Module exports
│   └── database.rs     # Database operations
└── components/
    ├── mod.rs          # Component exports
    ├── todo_item.rs    # Individual todo
    └── todo_form.rs    # Add todo form

migrations/
└── 001_create_todos.sql # Database schema

assets/
└── style.css           # shadcn-inspired styles

docs/
├── architecture.md     # System design
├── development-plan.md # Implementation roadmap
├── setup.md           # Installation guide
└── project-guide.md   # This file
```

## How to Add New Features

### Adding Frontend Features

#### 1. **New Component**

Create `src/components/todo_filter.rs`:

```rust
use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub enum FilterType {
    All,
    Active,
    Completed,
}

#[component]
pub fn TodoFilter(
    current_filter: FilterType,
    on_filter_change: EventHandler<FilterType>,
) -> Element {
    rsx! {
        div {
            class: "filter-buttons",
            button {
                class: if current_filter == FilterType::All { "active" } else { "" },
                onclick: move |_| on_filter_change.call(FilterType::All),
                "All"
            }
            button {
                class: if current_filter == FilterType::Active { "active" } else { "" },
                onclick: move |_| on_filter_change.call(FilterType::Active),
                "Active"
            }
            button {
                class: if current_filter == FilterType::Completed { "active" } else { "" },
                onclick: move |_| on_filter_change.call(FilterType::Completed),
                "Completed"
            }
        }
    }
}
```

#### 2. **Add to Module**

Update `src/components/mod.rs`:

```rust
pub mod todo_filter;
pub use todo_filter::{TodoFilter, FilterType};
```

#### 3. **Use in Main App**

Update `src/main.rs`:

```rust
let mut filter = use_signal(|| FilterType::All);

// Filter todos based on current filter
let filtered_todos = use_memo(move || {
    let todos = todos.read();
    let current_filter = filter.read();
    match *current_filter {
        FilterType::All => todos.clone(),
        FilterType::Active => todos.iter().filter(|t| !t.completed).cloned().collect(),
        FilterType::Completed => todos.iter().filter(|t| t.completed).cloned().collect(),
    }
});

// Add to JSX
TodoFilter {
    current_filter: filter(),
    on_filter_change: move |new_filter| filter.set(new_filter),
}
```

### Adding Backend Features

#### 1. **New Data Model**

Add to `src/models/todo.rs`:

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TodoCategory {
    pub id: Uuid,
    pub name: String,
    pub color: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateTodoCategory {
    pub name: String,
    pub color: String,
}
```

#### 2. **Database Migration**

Create `migrations/002_add_categories.sql`:

```sql
CREATE TABLE todo_categories (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(100) NOT NULL,
    color VARCHAR(7) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

ALTER TABLE todos ADD COLUMN category_id UUID REFERENCES todo_categories(id);
```

#### 3. **Service Methods**

Add to `src/services/database.rs`:

```rust
impl TodoService {
    pub async fn create_category(&self, category: CreateTodoCategory) -> Result<TodoCategory, sqlx::Error> {
        let row = sqlx::query(
            "INSERT INTO todo_categories (name, color) VALUES ($1, $2) RETURNING *"
        )
        .bind(&category.name)
        .bind(&category.color)
        .fetch_one(&self.pool)
        .await?;

        Ok(TodoCategory {
            id: row.get("id"),
            name: row.get("name"),
            color: row.get("color"),
            created_at: row.get("created_at"),
        })
    }

    pub async fn get_categories(&self) -> Result<Vec<TodoCategory>, sqlx::Error> {
        let rows = sqlx::query("SELECT * FROM todo_categories ORDER BY name")
            .fetch_all(&self.pool)
            .await?;

        let categories = rows.into_iter().map(|row| TodoCategory {
            id: row.get("id"),
            name: row.get("name"),
            color: row.get("color"),
            created_at: row.get("created_at"),
        }).collect();

        Ok(categories)
    }
}
```

#### 4. **Update Existing Queries**

Modify existing queries to include category data:

```rust
pub async fn get_all(&self) -> Result<Vec<Todo>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT t.*, c.name as category_name, c.color as category_color 
         FROM todos t 
         LEFT JOIN todo_categories c ON t.category_id = c.id 
         ORDER BY t.created_at DESC"
    )
    .fetch_all(&self.pool)
    .await?;
    
    // Map results including category data
}
```

### Adding API Endpoints (Future Enhancement)

For a full-stack application, add REST API endpoints:

#### 1. **Create API Module**

Create `src/api/mod.rs`:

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

pub fn create_router(service: TodoService) -> Router {
    Router::new()
        .route("/api/todos", get(get_todos).post(create_todo))
        .route("/api/todos/:id", put(update_todo).delete(delete_todo))
        .route("/api/categories", get(get_categories).post(create_category))
        .with_state(service)
}

async fn get_todos(State(service): State<TodoService>) -> Result<Json<Vec<Todo>>, StatusCode> {
    match service.get_all().await {
        Ok(todos) => Ok(Json(todos)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn create_todo(
    State(service): State<TodoService>,
    Json(todo): Json<CreateTodo>,
) -> Result<Json<Todo>, StatusCode> {
    match service.create(todo).await {
        Ok(todo) => Ok(Json(todo)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
```

#### 2. **Frontend API Client**

Create `src/services/api.rs`:

```rust
use gloo_net::http::Request;
use crate::models::*;

pub struct ApiClient {
    base_url: String,
}

impl ApiClient {
    pub fn new(base_url: String) -> Self {
        Self { base_url }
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
}
```

## Development Workflow

### 1. **Database Changes**
```bash
# Create migration
sqlx migrate add feature_name

# Edit migration file
# migrations/XXX_feature_name.sql

# Run migration
sqlx migrate run
```

### 2. **Frontend Development**
```bash
# Start development server
dx serve

# Build for production
dx build --release
```

### 3. **Testing**
```bash
# Run tests
cargo test

# Check WASM compilation
cargo check --target wasm32-unknown-unknown
```

## Best Practices

### Frontend
- Use `use_signal` for local component state
- Use `use_memo` for computed values
- Keep components small and focused
- Handle loading and error states

### Backend
- Use prepared statements (SQLx handles this)
- Implement proper error handling
- Use transactions for multi-step operations
- Add database indexes for performance

### General
- Follow Rust naming conventions
- Write comprehensive tests
- Document public APIs
- Use type-safe database queries

## Common Patterns

### State Management
```rust
// Local state
let mut count = use_signal(|| 0);

// Computed state
let doubled = use_memo(move || count() * 2);

// Effect for side effects
use_effect(move || {
    spawn(async move {
        // Async operation
    });
});
```

### Error Handling
```rust
// Service layer
pub async fn get_todos(&self) -> Result<Vec<Todo>, TodoError> {
    match sqlx::query("SELECT * FROM todos").fetch_all(&self.pool).await {
        Ok(rows) => Ok(map_rows(rows)),
        Err(e) => Err(TodoError::Database(e)),
    }
}

// Component layer
match service.get_todos().await {
    Ok(todos) => todos_signal.set(todos),
    Err(e) => error_signal.set(Some(e.to_string())),
}
```

This guide provides a foundation for extending the TODO app with new features while maintaining clean architecture and best practices.
