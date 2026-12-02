.PHONY: help install-deps dev dev-core dev-gateway dev-client test test-core test-gateway test-client migrate-gateway migrate-core migration-gen-gateway build build-core build-gateway build-client clean start npm-start

# Default target
help:
	@echo "Traffic Flow Prediction - Development Commands"
	@echo ""
	@echo "Prerequisites: MySQL 8.0+, Redis 7+, Node.js 20+, Rust 1.75+"
	@echo ""
	@echo "🚀 Quick Start (Recommended):"
	@echo "  npm start              - Start ALL services (Core + Gateway + Client)"
	@echo "  npm run install:all    - Install all dependencies"
	@echo "  npm run migrate:gateway - Run gateway migrations"
	@echo "  npm run migrate:core    - Run core migrations"
	@echo ""
	@echo "Development (Individual Services):"
	@echo "  make dev-core       - Run Rust core only (port 8080)"
	@echo "  make dev-gateway    - Run NestJS gateway only (port 3000)"
	@echo "  make dev-client     - Run React client only (port 5173)"
	@echo ""
	@echo "Testing:"
	@echo "  make test-core      - Run Rust core tests"
	@echo "  make test-gateway   - Run NestJS gateway tests"
	@echo "  make test-client    - Run React client tests"
	@echo "  make test           - Run all tests"
	@echo ""
	@echo "Building:"
	@echo "  make build-core     - Build Rust core for production"
	@echo "  make build-gateway  - Build NestJS gateway for production"
	@echo "  make build-client   - Build React client for production"
	@echo "  make build          - Build all for production"
	@echo ""
	@echo "Database:"
	@echo "  make migrate-gateway - Run gateway migrations (TypeORM)"
	@echo "  make migrate-core    - Run core migrations (SQLx)"
	@echo "  make migration-gen-gateway NAME=name - Generate gateway migration"
	@echo ""
	@echo "Cleanup:"
	@echo "  make clean          - Remove build artifacts"

# NPM-based commands (recommended)
npm-start:
	npm start

npm-install-all:
	npm run install:all

npm-migrate-gateway:
	npm run migrate:gateway

npm-migrate-core:
	npm run migrate:core

npm-build-all:
	npm run build:all

npm-test-all:
	npm run test:all

# Traditional Make commands
install-deps:
	@echo "Installing root dependencies..."
	npm install
	@echo "Installing client dependencies..."
	cd client && npm install
	@echo "Installing gateway dependencies..."
	cd gateway && npm install
	@echo "Building Rust core..."
	cd traffic-core && cargo build

# Development servers
dev-core:
	cd traffic-core && cargo run

dev-gateway:
	cd gateway && npm run start:dev

dev-client:
	cd client && npm run dev

dev:
	@echo "Run these in separate terminals:"
	@echo "  Terminal 1: make dev-core"
	@echo "  Terminal 2: make dev-gateway"
	@echo "  Terminal 3: make dev-client"
	@echo ""
	@echo "Or simply run: npm start"

# Testing
test-core:
	cd traffic-core && cargo test

test-gateway:
	cd gateway && npm run test

test-client:
	cd client && npm run test

test: test-core test-gateway test-client

# Database migrations
migrate-gateway:
	cd gateway && npm run migration:run

migrate-core:
	cd traffic-core && sqlx migrate run

migration-gen-gateway:
	@if [ -z "$(NAME)" ]; then echo "Usage: make migration-gen-gateway NAME=migration_name"; exit 1; fi
	cd gateway && npm run migration:generate -- -n $(NAME)

# Building
build-core:
	cd traffic-core && cargo build --release

build-gateway:
	cd gateway && npm run build

build-client:
	cd client && npm run build

build: build-core build-gateway build-client

# Cleanup
clean:
	rm -rf client/dist client/node_modules
	rm -rf gateway/dist gateway/node_modules
	rm -rf traffic-core/target
	rm -rf node_modules