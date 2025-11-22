# TODO App - Dioxus + PostgreSQL POC

A comprehensive TODO application built with Rust, Dioxus, and PostgreSQL, demonstrating modern full-stack development patterns.

## 🚀 Quick Start

1. **Start the database:**
   ```bash
   docker compose up -d
   ```

2. **Run migrations:**
   ```bash
   sqlx migrate run
   ```

3. **Start the app:**
   ```bash
   dx serve
   ```

4. **Open browser:**
   Navigate to `http://localhost:8080`

## ✨ Features

- ✅ **Full CRUD Operations** - Create, read, update, delete todos
- ✅ **Modern UI** - Clean shadcn-inspired design
- ✅ **Type Safety** - End-to-end type safety with Rust
- ✅ **Reactive State** - Real-time UI updates with Dioxus signals
- ✅ **Database Persistence** - PostgreSQL with SQLx
- ✅ **WASM Frontend** - Fast, efficient web application
- ✅ **Docker Ready** - Complete containerization

## 🏗️ Tech Stack

### Frontend
- **[Dioxus](https://dioxuslabs.com/)** - Rust UI framework
- **WASM** - WebAssembly for performance
- **CSS** - shadcn-inspired styling

### Backend
- **[SQLx](https://github.com/launchbadge/sqlx)** - Async PostgreSQL driver
- **[Tokio](https://tokio.rs/)** - Async runtime
- **PostgreSQL** - Primary database

### Development
- **Docker Compose** - Local development environment
- **Migrations** - Database schema management

## 📁 Project Structure

```
src/
├── main.rs              # Application entry point
├── models/
│   ├── mod.rs          # Data model exports
│   └── todo.rs         # Todo data structures
├── services/
│   ├── mod.rs          # Service layer exports
│   └── database.rs     # Database operations
└── components/
    ├── mod.rs          # UI component exports
    ├── todo_item.rs    # Individual todo component
    └── todo_form.rs    # Add todo form component

migrations/
└── 001_create_todos.sql # Database schema

docs/
├── architecture.md      # System architecture
├── development-plan.md  # Development roadmap
├── setup.md            # Setup instructions
├── project-guide.md    # Feature development guide
├── api-guide.md        # Backend API development
└── testing-deployment.md # Testing & deployment

assets/
└── style.css           # Application styles
```

## 🛠️ Development

### Prerequisites

- Rust (latest stable)
- Docker & Docker Compose
- SQLx CLI: `cargo install sqlx-cli`
- Dioxus CLI: `cargo install dioxus-cli`

### Local Development

```bash
# Clone repository
git clone <repository-url>
cd poc-dioxus-rust

# Start database
docker compose up -d postgres

# Run migrations
sqlx migrate run

# Start development server
dx serve

# In another terminal, run tests
cargo test
```

### Database Management

```bash
# Create new migration
sqlx migrate add migration_name

# Run migrations
sqlx migrate run

# Revert last migration
sqlx migrate revert

# Reset database
docker compose down -v && docker compose up -d postgres
```

## 📚 Documentation

### Core Guides
- **[Project Guide](docs/project-guide.md)** - How the app works and how to add features
- **[API Guide](docs/api-guide.md)** - Backend development and API creation
- **[Testing & Deployment](docs/testing-deployment.md)** - Testing strategies and deployment options

### Architecture
- **[Architecture Overview](docs/architecture.md)** - System design and components
- **[Development Plan](docs/development-plan.md)** - Implementation roadmap
- **[Setup Instructions](docs/setup.md)** - Detailed setup guide

## 🧪 Testing

```bash
# Run all tests
cargo test

# Run specific test module
cargo test database

# Run integration tests
cargo test --test integration_test

# Test WASM compilation
cargo check --target wasm32-unknown-unknown
```

## 🚢 Deployment

### Docker Production

```bash
# Build production image
docker build -t todo-app .

# Run with docker-compose
POSTGRES_PASSWORD=secure_password docker-compose -f docker-compose.prod.yml up -d
```

### Cloud Platforms

The app is ready for deployment on:
- **Railway** - Zero-config deployment
- **Fly.io** - Global edge deployment
- **Heroku** - Traditional PaaS
- **DigitalOcean** - VPS deployment

See [Testing & Deployment Guide](docs/testing-deployment.md) for detailed instructions.

## 🎯 Example Features to Add

### Frontend Features
- **Filtering** - Filter todos by status (all/active/completed)
- **Search** - Search todos by title/description
- **Categories** - Organize todos with categories
- **Drag & Drop** - Reorder todos with drag and drop
- **Dark Mode** - Theme switching

### Backend Features
- **User Authentication** - JWT-based auth
- **API Endpoints** - REST API for mobile apps
- **Real-time Updates** - WebSocket notifications
- **File Attachments** - Upload files to todos
- **Due Dates** - Schedule todos with reminders

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/amazing-feature`
3. Make your changes following the project structure
4. Add tests for new functionality
5. Run tests: `cargo test`
6. Commit changes: `git commit -m 'Add amazing feature'`
7. Push to branch: `git push origin feature/amazing-feature`
8. Open a Pull Request

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- [Dioxus](https://dioxuslabs.com/) - Amazing Rust UI framework
- [SQLx](https://github.com/launchbadge/sqlx) - Excellent async SQL toolkit
- [shadcn/ui](https://ui.shadcn.com/) - Design inspiration
- Rust community for incredible tooling and support

---

**Built with ❤️ and Rust 🦀**
