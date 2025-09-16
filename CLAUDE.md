# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

### Build & Run
```bash
# Build
cargo build

# Release build
cargo build --release

# Run MCP server
cargo run --bin law-mcp

# Run with debug greeting
cargo run -- --name "World"

# Run MCP server explicitly
cargo run -- --server
```

### Testing
```bash
# Run all tests
cargo test

# Fast test execution with cargo-nextest (recommended)
cargo nextest run

# Run a single test
cargo test test_name

# Generate coverage (requires cargo-llvm-cov)
cargo llvm-cov nextest --lcov --output-path lcov.info
```

### Quality Checks
```bash
# Format check
cargo fmt -- --check

# Apply formatting
cargo fmt

# Static analysis with Clippy
cargo clippy
```

## Architecture

### Project Overview
This is an MCP (Model Context Protocol) server that provides access to Japan's e-Gov Law API v2. It serves as a bridge between AI assistants and the Japanese legal database, allowing natural language queries of legal documents.

### Core Components

#### 1. MCP Server (`src/mcp.rs`)
- **Purpose**: Implements the MCP protocol server using `rust-mcp-sdk`
- **Key Features**:
  - Stdio transport for communication with AI assistants
  - Three main tools: `query`, `keyword_search`, and `get_law_text`
  - Auto-generated JSON schemas using `mcp_tool` macro
- **Tools**:
  - `query`: Natural language interface that routes to appropriate API endpoints
  - `keyword_search`: Full-text search in legal documents with keyword highlighting
  - `get_law_text`: Retrieve complete legal document text by ID/number

#### 2. Law API Client (`src/lawapi.rs`)
- **Purpose**: HTTP client for Japan's e-Gov Law API v2
- **Base URL**: `https://laws.e-gov.go.jp/api/2`
- **Key Features**:
  - Async HTTP client with proper headers and user agent
  - JSON response parsing with BOM handling
  - Error handling for HTTP, URL, and JSON parsing errors
- **API Endpoints**:
  - `/keyword`: Full-text search with pagination and date filtering
  - `/law_data/{id}`: Retrieve law documents by ID, number, or revision ID

#### 3. CLI Interface (`src/main.rs`)
- **Purpose**: Entry point with command-line argument parsing
- **Features**:
  - `--server`: Start MCP server (default mode)
  - `--name`: Debug greeting mode
  - Tracing/logging setup with environment variable control

### Data Models
The API response models in `lawapi.rs` represent:
- **KeywordResponse**: Search results with pagination info and hit items
- **LawDataResponse**: Complete law document with metadata and full text
- **LawInfo/RevisionInfo**: Legal document metadata (IDs, dates, titles)
- **Sentence**: Text snippets with position information for search hits

### Dependencies
- **rust-mcp-sdk**: MCP protocol implementation with macros for tool definitions
- **reqwest**: Async HTTP client with compression and TLS support
- **clap**: CLI argument parsing with derive macros
- **tokio**: Async runtime
- **serde/serde_json**: JSON serialization
- **tracing**: Structured logging

### CI/CD Configuration
- **Rust version**: Fixed to 1.89 in `rust-toolchain.toml`
- **Edition**: Uses Rust 2024 edition
- **ci.yaml**: Runs formatting, Clippy, build, and tests across platforms
- **release.yaml**: Cross-platform releases via GoReleaser for multiple architectures
- **Coverage**: Generated on Linux using cargo-llvm-cov with octocov reporting