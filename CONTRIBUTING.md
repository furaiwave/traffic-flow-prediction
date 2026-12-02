# Contributing to Traffic Flow Prediction

Thank you for your interest in contributing! This document provides guidelines for contributing to this university project.

## Project Structure

```
traffic-flow-prediction/
├── client/                 # React + TypeScript + Vite + shadcn/ui
├── gateway/                # NestJS API Gateway with TypeORM + MySQL
├── traffic-core/           # Rust High-Performance Backend with sqlx + MySQL
├── Makefile                # Development commands
└── README.md
```

## Development Setup

### Prerequisites

- **Node.js** 20+
- **Rust** 1.75+
- **MySQL** 8.0+
- **Redis** 7+ (optional)
- **pnpm** (recommended) or npm

### Quick Start (One Command!)

1. **Clone and navigate:**
   ```bash
   git clone <repository-url>
   cd traffic-flow-prediction
   ```

2. **Start MySQL and Redis:**
   ```bash
   # Using system services
   sudo systemctl start mysql redis
   # Or start manually
   mysqld
   redis-server
   ```

3. **Create databases:**
   ```sql
   CREATE DATABASE traffic_gateway CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
   CREATE DATABASE traffic_data CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
   CREATE USER 'traffic_user'@'localhost' IDENTIFIED BY 'traffic_pass';
   GRANT ALL PRIVILEGES ON traffic_gateway.* TO 'traffic_user'@'localhost';
   GRANT ALL PRIVILEGES ON traffic_data.* TO 'traffic_user'@'localhost';
   FLUSH PRIVILEGES;
   ```

4. **Install all dependencies (one command):**
   ```bash
   npm run install:all
   ```
   This installs root dependencies, client dependencies, gateway dependencies, and builds the Rust core.

5. **Run migrations:**
   ```bash
   # Gateway (TypeORM)
   npm run migrate:gateway
   
   # Core (SQLx) - requires sqlx-cli
   cargo install sqlx-cli --no-default-features --features mysql
   npm run migrate:core
   ```

6. **Configure environment:**
   ```bash
   cp gateway/.env.example gateway/.env
   cp traffic-core/.env.example traffic-core/.env
   cp client/.env.example client/.env
   # Edit each .env with your MySQL credentials
   ```

7. **Start everything with ONE command:**
   ```bash
   npm start
   ```
   This starts all three services simultaneously:
   - **Rust Core** on http://localhost:8080
   - **NestJS Gateway** on http://localhost:3000
   - **React Client** on http://localhost:5173

8. **Access applications:**
   - Client: http://localhost:5173
   - Gateway API: http://localhost:3000/api
   - Gateway Swagger: http://localhost:3000/api/docs
   - Core API: http://localhost:8080/api/v1
   - Core Health: http://localhost:8080/api/v1/health

### Alternative: Manual Development

If you prefer running services separately:

```bash
# Terminal 1 - Rust Core
npm run start:core
# or
cd traffic-core && cargo run

# Terminal 2 - NestJS Gateway
npm run start:gateway
# or
cd gateway && npm run start:dev

# Terminal 3 - React Client
npm run start:client
# or
cd client && npm run dev
```

## Development Workflow

### Branch Strategy

- `main` - Stable release branch
- `develop` - Integration branch for features
- `feature/*` - Feature branches
- `fix/*` - Bug fix branches
- `docs/*` - Documentation updates

### Commit Messages

Follow conventional commits:
```
type(scope): description

[optional body]

[optional footer]
```

Types: `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`

Example:
```
feat(traffic): add ARIMA forecasting model
fix(gateway): fix forecast request validation
docs(readme): update API documentation
```

### Code Style

#### Rust (traffic-core)
```bash
# Format
cargo fmt

# Lint
cargo clippy -- -D warnings

# Test
cargo test
```

#### TypeScript (client & gateway)
```bash
# Format
pnpm run format

# Lint
pnpm run lint

# Type check
tsc --noEmit
```

### Pull Request Process

1. Create a feature branch from `develop`
2. Make your changes with tests
3. Ensure all checks pass:
   - `cargo fmt && cargo clippy && cargo test` (core)
   - `pnpm run lint && pnpm run test` (gateway & client)
4. Update documentation if needed
5. Create PR with clear description
6. Request review from maintainers

## Architecture Guidelines

### Rust Core (traffic-core)

- **Performance first**: Use zero-cost abstractions, avoid unnecessary allocations
- **Error handling**: Use `thiserror` for error types, `anyhow` for application errors
- **Async**: Use `tokio` for async runtime, prefer `async/await`
- **Database**: Use `sqlx` with compile-time checked queries for MySQL
- **ML**: Prefer `linfa` for traditional ML, `tch-rs` for PyTorch models (feature-gated)
- **Observability**: Use `tracing` for structured logging

### NestJS Gateway

- **Modular**: Feature-based traffic and core client modules
- **Validation**: Use `class-validator` with DTOs
- **API**: RESTful with OpenAPI/Swagger documentation
- **Database**: TypeORM with MySQL
- **ORM Patterns**: Use Repository pattern, avoid direct entity manipulation in controllers

### React Client

- **State**: TanStack Query for server state, Zustand for client state
- **UI**: shadcn/ui components with Tailwind CSS
- **Forms**: React Hook Form with Zod validation
- **Routing**: React Router v6
- **TypeScript**: Strict mode enabled

## Testing

### Unit Tests
- Rust: `cargo test` (placed in `#[cfg(test)]` modules)
- NestJS: `pnpm run test` (Jest, `*.spec.ts` files)
- React: `pnpm run test` (Vitest, `*.test.tsx` files)

### Integration Tests
- Gateway: `pnpm run test:e2e`
- Core: Integration tests in `tests/` directory

### Test Coverage
Target: >80% coverage for critical paths

## Database Migrations

### Gateway (TypeORM)
```bash
# Create migration
pnpm run migration:generate -- -n migration_name

# Apply in development
pnpm run migration:run

# Revert
pnpm run migration:revert
```

### Core (SQLx)
```bash
# Create migration
sqlx migrate add migration_name

# Apply
sqlx migrate run

# Revert
sqlx migrate revert
```

## Adding New Forecasting Models (Rust Core)

1. Implement `ForecastModel` trait in `src/ml.rs`
2. Register in `MlEngine::register_default_models()`
3. Add model info to `ModelInfo`
4. Write unit tests for the model
5. Update configuration if needed

## Adding New API Endpoints

1. **Core**: Add route in `src/api/`, handler in appropriate module
2. **Gateway**: Add DTO, service method, controller endpoint
3. **Client**: Add API function, React Query hook, UI component
4. Update OpenAPI documentation

## Database Schema Changes

1. Create migration files for both databases
2. Update corresponding entities/models
3. Update repository methods
4. Test migration up/down

## Troubleshooting

### Common Issues

**Port conflicts:**
- Gateway: 3000
- Core: 8080
- Client: 5173
- MySQL: 3306
- Redis: 6379

**MySQL connection refused:**
```bash
# Check MySQL status
sudo systemctl status mysql
# Check connection
mysql -u traffic_user -p traffic_gateway
```

**Rust compilation slow:**
```bash
# Use mold linker
export RUSTFLAGS="-C link-arg=-fuse-ld=mold"
cargo build
```

**Node modules issues:**
```bash
# Clean reinstall
rm -rf node_modules pnpm-lock.yaml
pnpm install
```

**TypeORM synchronization issues:**
```bash
# In development, synchronize is enabled
# For production, always use migrations
pnpm run migration:run
```

## Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [NestJS Documentation](https://docs.nestjs.com/)
- [React Documentation](https://react.dev/)
- [shadcn/ui](https://ui.shadcn.com/)
- [TanStack Query](https://tanstack.com/query/)
- [TypeORM](https://typeorm.io/)
- [SQLx](https://github.com/launchbadge/sqlx)
- [MySQL Documentation](https://dev.mysql.com/doc/)
- [linfa ML](https://linfa.dev/)

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.