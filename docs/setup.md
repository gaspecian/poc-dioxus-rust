# Setup Instructions

## Prerequisites

- Rust (latest stable version)
- Docker and Docker Compose
- Git

## Quick Start

1. **Clone and navigate to project**
   ```bash
   cd /home/gspecian/Projetos/Estudos/poc-dioxus-rust
   ```

2. **Start the database**
   ```bash
   docker-compose up -d postgres
   ```

3. **Run database migrations**
   ```bash
   sqlx migrate run
   ```

4. **Start the development server**
   ```bash
   cargo run
   ```

5. **Open browser**
   Navigate to `http://localhost:8080`

## Development Workflow

### Database Management
```bash
# Start PostgreSQL
docker-compose up -d postgres

# View database logs
docker-compose logs postgres

# Connect to database
docker-compose exec postgres psql -U todouser -d todoapp

# Stop database
docker-compose down
```

### Application Development
```bash
# Install dependencies
cargo build

# Run in development mode (with hot reload)
cargo run

# Run tests
cargo test

# Format code
cargo fmt

# Check for issues
cargo clippy
```

### Database Migrations
```bash
# Create new migration
sqlx migrate add create_todos_table

# Run migrations
sqlx migrate run

# Revert last migration
sqlx migrate revert
```

## Environment Variables

Create a `.env` file in the project root:

```env
DATABASE_URL=postgresql://todouser:todopass@localhost:5432/todoapp
RUST_LOG=debug
```

## Project Structure After Setup

```
poc-dioxus-rust/
├── docs/
│   ├── architecture.md
│   ├── development-plan.md
│   └── setup.md
├── src/
│   ├── main.rs
│   ├── components/
│   ├── services/
│   ├── models/
│   └── styles/
├── migrations/
├── assets/
├── Cargo.toml
├── docker-compose.yml
├── .env
└── README.md
```

## Troubleshooting

### Common Issues

1. **Database connection failed**
   - Ensure PostgreSQL container is running: `docker-compose ps`
   - Check connection string in `.env`

2. **Cargo build fails**
   - Update Rust: `rustup update`
   - Clean build cache: `cargo clean`

3. **Port already in use**
   - Change port in `main.rs` or kill existing process

4. **WASM compilation issues**
   - Install wasm-pack: `cargo install wasm-pack`
   - Add wasm target: `rustup target add wasm32-unknown-unknown`

### Useful Commands

```bash
# Check Docker containers
docker-compose ps

# View application logs
cargo run 2>&1 | tee app.log

# Database shell access
docker-compose exec postgres psql -U todouser -d todoapp

# Reset database
docker-compose down -v && docker-compose up -d postgres
```

## Next Steps

After setup is complete:

1. Review the architecture documentation
2. Follow the development plan
3. Start with Phase 1: Project Setup
4. Implement features incrementally
5. Test each component as you build

## Performance Tips

- Use `cargo build --release` for production builds
- Enable database connection pooling for better performance
- Consider using `cargo watch` for automatic rebuilds during development

```bash
# Install cargo-watch for auto-rebuild
cargo install cargo-watch

# Auto-rebuild on file changes
cargo watch -x run
```
