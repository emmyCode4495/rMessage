# Messaging Backend

Real-time messaging backend inspired by Discord / Telegram / WhatsApp.

Built with **Rust**, **Axum**, **Tokio**, **PostgreSQL (SQLx)**, **Redis**, and **WebSockets**.

## Features

- User authentication & authorization (JWT + Argon2)
- Real-time messaging via WebSockets
- Direct messages (DMs) and group chats
- Online / offline presence
- Typing indicators
- Message delivery & read receipts
- File & image uploads
- Cursor-based message pagination
- Docker-ready (Postgres + Redis + MinIO)

## Quick Start

### 1. Prerequisites

- Rust 1.83+ (`rustup`)
- Docker & Docker Compose
- (Optional) `sqlx-cli`: `cargo install sqlx-cli --no-default-features --features postgres`

### 2. Start infrastructure

```bash
docker compose up -d
```

This starts:

| Service  | Port  | Credentials              |
|----------|-------|--------------------------|
| Postgres | 5432  | messaging / messaging     |
| Redis    | 6379  | –                        |
| MinIO    | 9000  | minioadmin / minioadmin  |

### 3. Configure environment

```bash
cp .env.example .env
# Edit JWT_SECRET to a long random string
```

### 4. Run the server

```bash
cargo run
```

The API will be available at `http://localhost:8080`.

Migrations run automatically on startup.

### 5. Health check

```bash
curl http://localhost:8080/health
```

## API Overview

### Auth

| Method | Path                | Description              |
|--------|---------------------|--------------------------|
| POST   | `/api/auth/register`| Create account           |
| POST   | `/api/auth/login`   | Login → JWT tokens       |
| GET    | `/api/auth/me`      | Current user profile     |
| PUT    | `/api/auth/me`      | Update profile           |

### Chats

| Method | Path                | Description              |
|--------|---------------------|--------------------------|
| GET    | `/api/chats`        | List my chats            |
| POST   | `/api/chats/group`  | Create group             |
| GET    | `/api/chats/discover` | List groups you can join |
| POST   | `/api/chats/{id}/join` | Join a group           |
| GET    | `/api/users/search?q=` | Search users by name   |
| POST   | `/api/chats/dm`     | Create / get DM          |
| GET    | `/api/chats/:id`    | Get chat details         |

### Messages

| Method | Path                              | Description                |
|--------|-----------------------------------|----------------------------|
| GET    | `/api/messages/:chat_id`          | Paginated messages         |
| POST   | `/api/messages/:chat_id`          | Send text message          |
| POST   | `/api/messages/:chat_id/read/:id` | Mark message as read       |

### Files

| Method | Path                | Description              |
|--------|---------------------|--------------------------|
| POST   | `/api/files/upload` | Upload file (multipart)  |

### WebSocket

Connect to:

```
ws://localhost:8080/ws?token=<access_token>
```

#### Client → Server (JSON)

```json
{ "type": "join", "chat_id": "..." }
{ "type": "message", "chat_id": "...", "content": "Hello!" }
{ "type": "typing", "chat_id": "...", "is_typing": true }
{ "type": "read", "chat_id": "...", "message_id": "..." }
{ "type": "presence", "status": "online" }
{ "type": "ping" }
```

#### Server → Client

```json
{ "type": "ready", "user_id": "..." }
{ "type": "message", "id": "...", "chat_id": "...", ... }
{ "type": "typing", "chat_id": "...", "user_id": "...", "is_typing": true }
{ "type": "presence", "user_id": "...", "status": "online" }
{ "type": "receipt", "message_id": "...", "status": "read" }
{ "type": "error", "code": "...", "message": "..." }
{ "type": "pong" }
```

## Project Structure

```
src/
├── main.rs              # Entry point, router setup
├── lib.rs               # AppState + module re-exports
├── config.rs            # Environment configuration
├── error.rs             # Unified error type
├── auth/                # JWT, password hashing, middleware
├── users/               # User registration, login, profile
├── chats/               # DMs + groups
├── messages/            # Send, list, receipts
├── ws/                  # WebSocket gateway + connection manager
├── files/               # File upload
├── notifications/       # Push notifications (placeholder)
├── db/                  # PostgreSQL pool
└── redis/               # Redis connection + key helpers
```

## Development Notes

- **Cursor-based pagination** is used for messages (never offset).
- WebSocket connections are tracked in-memory with `DashMap`. For multi-instance deployments, replace fan-out with **Redis Pub/Sub**.
- File storage currently writes to local disk (`./uploads`). Swap for S3/MinIO in production.
- Presence and typing currently live in the WebSocket manager; Redis helpers are prepared for horizontal scaling.

## Next Steps / Roadmap

1. Redis Pub/Sub for multi-instance fan-out
2. Proper presence heartbeats + Redis TTL
3. Device token storage + FCM/APNs push
4. Message editing / soft-delete endpoints
5. Group roles & permissions
6. Rate limiting (tower middleware or Redis)
7. Full integration tests
8. Frontend (Next.js + TypeScript)

## License

MIT
