# TODO App Architecture

## Overview
A minimal TODO application built with Rust and Dioxus frontend, PostgreSQL database, and Docker Compose for local development.

## Technology Stack

### Frontend
- **Dioxus**: Rust-based UI framework for web applications
- **shadcn-style components**: Custom CSS components following shadcn design patterns
- **WASM**: WebAssembly for client-side execution

### Backend
- **Rust**: Core application logic
- **SQLx**: Async PostgreSQL driver
- **Tokio**: Async runtime

### Database
- **PostgreSQL**: Primary data store
- **Docker**: Containerized database for development

### Development Environment
- **Docker Compose**: Orchestrates PostgreSQL and application services
- **Hot reload**: Development server with live updates

## System Architecture

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   Dioxus Web    │    │   Rust Backend  │    │   PostgreSQL    │
│   (Frontend)    │◄──►│   (API Layer)   │◄──►│   (Database)    │
└─────────────────┘    └─────────────────┘    └─────────────────┘
```

## Data Model

### TODO Entity
```sql
CREATE TABLE todos (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    title VARCHAR(255) NOT NULL,
    description TEXT,
    completed BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);
```

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET    | /todos   | List all todos |
| POST   | /todos   | Create new todo |
| PUT    | /todos/:id | Update todo |
| DELETE | /todos/:id | Delete todo |

## Component Structure

```
src/
├── main.rs              # Application entry point
├── components/
│   ├── mod.rs
│   ├── todo_list.rs     # Main todo list component
│   ├── todo_item.rs     # Individual todo item
│   └── todo_form.rs     # Add/edit todo form
├── services/
│   ├── mod.rs
│   └── api.rs           # API communication layer
├── models/
│   ├── mod.rs
│   └── todo.rs          # Todo data structures
└── styles/
    └── shadcn.css       # shadcn-inspired styles
```

## State Management
- Local component state using Dioxus hooks
- API calls for persistence
- Optimistic updates for better UX

## Security Considerations
- Input validation on both client and server
- SQL injection prevention via SQLx prepared statements
- CORS configuration for development

## Performance Optimizations
- Minimal WASM bundle size
- Efficient re-rendering with Dioxus virtual DOM
- Connection pooling for database operations
