# Traffic Flow Analysis & Forecasting System

Computer model for analysis and forecasting of transport flows based on big data processing.

## Tech Stack

- **Client**: React 18+ / TypeScript 6.0+ / Vite 5+ / shadcn/ui (latest)
- **Gateway**: NestJS 10+ (API Gateway) with **TypeORM** + **MySQL**
- **Core Backend**: Rust (Axum) with **sqlx** + **MySQL**

## Architecture

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│   Client    │────▶│  Gateway    │────▶│  Rust Core  │
│  (React)    │     │  (NestJS)   │     │  (Axum)     │
└─────────────┘     └─────────────┘     └─────────────┘
                           │                    │
                           ▼                    ▼
                    ┌─────────────┐     ┌─────────────┐
                    │   MySQL     │     │   MySQL     │
                    │ (Gateway)   │     │ (Traffic)   │
                    └─────────────┘     └─────────────┘
```

## Project Structure

```
traffic-flow-prediction/
├── client/                 # React + Vite + shadcn/ui
│   ├── src/
│   │   ├── components/     # UI components (Layout, Sidebar, Header, ui/*)
│   │   ├── pages/          # Pages (Dashboard, Stations, Forecast, Profile, Settings)
│   │   ├── hooks/          # Custom hooks (useTheme, useQueries)
│   │   ├── lib/            # Utilities (api, utils)
│   │   ├── types/          # TypeScript types
│   │   ├── main.tsx        # Entry point
│   │   └── App.tsx         # Routing
│   ├── package.json, tsconfig, tailwind, vite configs
│
├── gateway/                # NestJS API Gateway
│   ├── src/
│   │   ├── traffic/        # Traffic & forecast controllers
│   │   ├── common/         # Core Client (HTTP to Rust)
│   │   ├── entities/       # TypeORM entities
│   │   ├── config/         # DataSource config
│   │   ├── app.module.ts, main.ts
│   │   └── migrations/     # TypeORM migrations
│   ├── package.json, nest-cli.json
│
├── traffic-core/           # Rust High-Performance Backend
│   ├── src/
│   │   ├── api/            # Axum routes (health, stations, data, forecast)
│   │   ├── ml/             # ML Engine (ARIMA, Linear, MA, ExpSmoothing, RF)
│   │   ├── services/       # Business logic
│   │   ├── db/             # SQLx repositories (MySQL)
│   │   ├── models/         # Data models
│   │   ├── config.rs, error.rs, main.rs, lib.rs
│   │   └── migrations/     # SQLx migrations (MySQL)
│   ├── Cargo.toml, config.toml
│
├── Makefile                # Development commands
├── README.md, CONTRIBUTING.md, LICENSE
└── .gitignore
```

## Getting Started

### Prerequisites

- **Node.js** 20+
- **Rust** 1.75+
- **MySQL** 8.0+
- **Redis** 7+ (optional, for caching)
- **npm** (comes with Node.js)

### Quick Start (Single Command!)

1. **Clone and navigate:**
   ```bash
   git clone <repository-url>
   cd traffic-flow-prediction
   ```

2. **Start MySQL and Redis:**
   ```bash
   # Using system services or local installation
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
   # Gateway
   cp gateway/.env.example gateway/.env
   # Edit gateway/.env with your MySQL credentials
   
   # Core
   cp traffic-core/.env.example traffic-core/.env
   # Edit traffic-core/.env with your MySQL credentials
   
   # Client
   cp client/.env.example client/.env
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
   - **Client (UI)**: http://localhost:5173
   - **Gateway API**: http://localhost:3000/api
   - **Gateway Swagger Docs**: http://localhost:3000/api/docs
   - **Core API**: http://localhost:8080/api/v1
   - **Core Health**: http://localhost:8080/api/v1/health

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

## Big data: the PeMS04 dataset

`data/PEMS04.npz` holds measurements of 307 highway sensors in California, taken every 5 minutes
during January and February 2018: about 5.2 million records of vehicle count, lane occupancy and
speed.

Import it into the core database (from `traffic-core/`, MySQL must be running):

```bash
cargo run --release --bin import_pems                              # all 5.2 million rows
cargo run --release --bin import_pems -- --sensors 20 --days 30    # a smaller sample
```

The full import took 67 seconds (about 78,000 rows per second) on a 12-thread PC with a default
MySQL 8.0 setup.

Then open the stations page and press the sync button: the imported stations (`PEMS04_000`, …)
appear in the interface. The dataset has no coordinates, so all of them get the same approximate
location.

Each station page shows an analysis of the traffic: morning and evening peak hours, daily and
weekly profiles, free-flow speed and congestion episodes (speed below 60% of free-flow). Hours are
in UTC.

### Experiment

```bash
cargo run --release --bin experiment
```

Compares the accuracy of all models on the dataset, measures model fitting time and analysis
throughput, and writes the report to [docs/experiment.md](docs/experiment.md). No database needed.

## API Endpoints

### Gateway (NestJS) - Port 3000
- `GET /api/stations` - List traffic stations
- `GET /api/stations/:id` - Get station details
- `POST /api/stations` - Create station
- `PATCH /api/stations/:id` - Update station
- `DELETE /api/stations/:id` - Delete station
- `POST /api/traffic/stations/sync` - Sync stations from core
- `GET /api/traffic/data/:stationId` - Get historical data
- `GET /api/traffic/data/:stationId/latest` - Get latest observations
- `GET /api/traffic/data/:stationId/analysis` - Profiles, peak hours, congestion
- `GET /api/traffic/data/:stationId/aggregated/hourly` - Hourly aggregates
- `GET /api/traffic/data/:stationId/aggregated/daily` - Daily aggregates
- `POST /api/forecast` - Request new forecast
- `GET /api/forecast/history` - Shared forecast history
- `GET /api/forecast/requests/:id` - Get forecast result
- `GET /api/forecast/models` - List available models
- `GET /api/forecast/models/:name/metrics` - Model metrics

### Rust Core - Port 8080
- `GET /api/v1/health` - Health check
- `GET /api/v1/info` - Server info
- `GET /api/v1/stations` - List stations
- `GET /api/v1/stations/:id` - Get station
- `POST /api/v1/stations` - Create station
- `PUT /api/v1/stations/:id` - Update station
- `DELETE /api/v1/stations/:id` - Delete station
- `POST /api/v1/data/ingest` - Ingest traffic data
- `GET /api/v1/data/station/:stationId` - Get station data
- `GET /api/v1/data/station/:stationId/latest` - Latest observations
- `GET /api/v1/data/station/:stationId/analysis` - Profiles, peak hours, congestion (`from`, `to` optional)
- `GET /api/v1/data/station/:stationId/aggregated/hourly` - Hourly aggregates
- `GET /api/v1/data/station/:stationId/aggregated/daily` - Daily aggregates
- `POST /api/v1/forecast` - Create forecast
- `GET /api/v1/forecast/:id` - Get forecast
- `GET /api/v1/forecast/station/:stationId` - List forecasts
- `GET /api/v1/forecast/models` - List models
- `GET /api/v1/forecast/models/:name/metrics` - Model metrics
- `POST /internal/stations/sync` - Sync from gateway
- `POST /internal/forecast/request` - Process gateway forecast request

## Database Schema

### Gateway Database (traffic_gateway)

Existing installations with a required forecast owner column must run `npm run migrate:gateway` before using the account-free API. The migration preserves existing forecast rows.
- `traffic_stations` - Station metadata (synced from core)
- `forecast_requests` - Forecast request history

### Core Database (traffic_data)
- `stations` - Traffic monitoring stations
- `traffic_observations` - Raw traffic observations (partitioned by month)
- `traffic_hourly` - Hourly aggregated data
- `traffic_daily` - Daily aggregated data
- `forecasts` - Generated forecasts
- `model_metrics` - Model performance tracking

## Environment Variables

### Gateway (.env)
```env
PORT=3000
NODE_ENV=development

# MySQL
DB_HOST=localhost
DB_PORT=3306
DB_USERNAME=traffic_user
DB_PASSWORD=traffic_pass
DB_NAME=traffic_gateway


# Core Service
CORE_URL=http://localhost:8080

# CORS
CORS_ORIGIN=http://localhost:5173
```

### Core (.env)
```env
TRAFFIC_SERVER_HOST=0.0.0.0
TRAFFIC_SERVER_PORT=8080

# MySQL
TRAFFIC_DATABASE_URL=mysql://traffic_user:traffic_pass@localhost:3306/traffic_data

# Redis (optional)
TRAFFIC_REDIS_URL=redis://localhost:6379

# ML
TRAFFIC_ML_DEFAULT_MODEL=auto

# Gateway
TRAFFIC_GATEWAY_URL=http://localhost:3000
```

### Client (.env)
```env
VITE_API_URL=http://localhost:3000/api
```

## Development Commands

```bash
# Gateway
cd gateway
pnpm run start:dev      # Development with hot reload
pnpm run build          # Production build
pnpm run test           # Run tests
pnpm run migration:generate -- -n migration_name
pnpm run migration:run
pnpm run migration:revert

# Core
cd traffic-core
cargo run               # Development
cargo build --release   # Production build
cargo test              # Run tests
sqlx migrate add migration_name
sqlx migrate run

# Client
cd client
pnpm run dev            # Development server
pnpm run build          # Production build
pnpm run test           # Run tests
```

## Forecasting Models

The Rust core includes seven forecasting models:

1. **Seasonal naive** (`seasonal_naive_v1`) - Baseline: the value from the same time a week (or day) earlier
2. **ARIMA** (`arima_v1`) - ARIMA(2,1,2), Hannan-Rissanen estimation
3. **Seasonal ARIMA** (`sarima_v1`) - ARMA on seasonal differences
4. **Linear Trend** (`linear_v1`) - Linear regression with daily and weekly Fourier harmonics
5. **Moving Average** (`moving_avg_v1`) - Mean of the latest observations
6. **Exponential Smoothing** (`exp_smoothing_v1`) - Holt-Winters with a daily season
7. **Random Forest** (`rf_v1`) - Decision tree ensemble with lag and time-of-day features

With `auto` (the default) every model is backtested on the latest data and the one with the lowest
mean absolute error is used; a model can also be chosen explicitly. A forecast trains on the three
weeks before the station's latest observation and starts right after it.

## License

MIT - University Project