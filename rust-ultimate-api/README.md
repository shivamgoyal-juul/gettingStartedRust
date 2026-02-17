# 🛡️ Rust Ultimate CRUD API

A thread-safe REST API built to demonstrate professional Rust backend patterns.

## Features
- **Shared Memory State**: Uses `Arc<Mutex<Vec<User>>>`.
- **Duplicate Prevention**: Returns `409 Conflict` on duplicate IDs.
- **Path Extraction**: Dynamic routing for item deletion.
- **REST Best Practices**: Correct usage of HTTP Status Codes (201, 204, 404, 409).

## API Endpoints
| Method | Path | Description | Success Code |
| :--- | :--- | :--- | :--- |
| GET | `/users` | List all users | 200 OK |
| POST | `/users` | Create user | 201 Created |
| DELETE | `/users/:id` | Remove user | 204 No Content |

## API Success Code Meaning

| Success Code | Why You Got That |
| :--- | :--- |
| 200 OK | Standard success for GET.|
| 201 Created | You successfully added a new user.|
| 204 No Content | Success, but there's no data to send back (standard for DELETE).|
| 404 Not Found	| The ID you put in the URL doesn't exist in your list.|
|409 Conflict | You tried to use an ID that is already taken.|