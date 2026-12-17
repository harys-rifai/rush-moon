# Moonlight Go Applications - Rush Monorepo

This repository contains Go applications managed with **Rush** monorepo build tool.

## Overview

Two Go applications are managed in this monorepo:

### 1. moonlight-agent
- **Path**: `internal/cmd/agent/` (copied to `agent/`)
- **Description**: SSH agent for Moonlight authentication and key management
- **Tags**: `go`, `agent`

### 2. moonlight-hub
- **Path**: `internal/cmd/hub/` (copied to `hub/`)
- **Description**: Hub coordination service for Moonlight network management
- **Tags**: `go`, `hub`

## Rush Configuration

This project uses **Rush Multi-Project Build Tool** (v5.182.2) to manage the Go monorepo.

### Available Rush Commands

```bash
# Install dependencies
rush install

# Build all projects
rush build

# List projects
rush list

# Build with tag selection
rush build --select-tag go

# Run applications
./run.sh          # Run both applications
./run.sh agent    # Run moonlight-agent only
./run.sh hub      # Run moonlight-hub only
```

### Project Selection

You can select projects by tags:
```bash
rush list --only tag:go    # List Go projects
rush build --select-tag go # Build Go projects
```

## Getting Started

### Prerequisites

- Node.js v20.20.2 or v21.x
- pnpm v9.15.9
- Go runtime
- PostgreSQL database
- Redis (for caching)

### Installation

```bash
# 1. Install dependencies
rush install

# 2. Configure environment
cp .env.example .env
# Edit .env with your database credentials

# 3. Build the applications
rush build

# 4. Run the applications
./run.sh
```

### Environment Variables

See `.env` file for configuration options:

- `DATABASE_URL` - PostgreSQL connection string
- `REDIS_URL` - Redis connection for caching
- `APP_URL` - Application base URL
- `APP_TIMEZONE` - Timezone setting
- `PORT` - Server port
- `MODE` - Development/production mode

## Database Configuration

The applications use **PostgreSQL** database via **PocketBase**.

### Database Setup

1. Install PostgreSQL
2. Create the database and user
3. Update `.env` with your `DATABASE_URL`:
   ```
   DATABASE_URL=postgres://username:password@host:port/dbname?sslmode=disable
   ```

4. Run migrations or initialize the database:
   ```bash
   # The hub application initializes the database on first run
   ./run.sh hub
   ```

### Redis Configuration

Optional caching layer:
```
REDIS_URL=redis://:password@host:port/1
REDIS_PASSWORD=your_redis_password
```

## Development

### Running Individual Applications

```bash
# Run agent in development mode
cd agent
go run agent.go

# Run hub in development mode  
cd hub
go run hub.go
```

### Using Rush run-Scripts

```bash
# Check available scripts
rush run --help

# Run custom scripts from common/scripts
```

## Git Workflow

### Push to GitHub

```bash
./push.sh
```

This script will:
1. Add all changes (`git add -A`)
2. Commit with timestamp
3. Set branch to `main`
4. Push to `https://github.com/harys-rifai/rush-moon.git`

### Creating New Rush Projects

To add a new Go project:

1. Create the project folder
2. Add project configuration to `rush.json`
3. Run `rush init` to update configurations
4. Run `rush install` to link dependencies

## License

Proprietary - Harys Rifai