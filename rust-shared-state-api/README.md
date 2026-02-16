# Rust Shared-State REST API (Axum)

This project is a modern REST API built with **Axum** and **Tokio**. It demonstrates how to handle **Shared State** in Rust using thread-safe smart pointers (`Arc` and `Mutex`), allowing data to persist in memory across multiple HTTP requests.

---

## Tech Stack
- **Rust**: The core systems language.
- **Axum**: A modular, type-safe web framework.
- **Tokio**: The industry-standard asynchronous runtime.
- **Serde**: High-performance JSON serialization and deserialization.

---

## Core Concepts Learned

### 1. The Shared State Pattern
In an asynchronous server, multiple requests are handled simultaneously. To prevent "Data Races," I used:
- **`Arc<T>` (Atomic Reference Counter)**: Allows multiple handlers to "own" the database.
- **`Mutex<T>` (Mutual Exclusion)**: Ensures only one thread can modify the user list at any given time.



### 2. JSON Serialization
By leveraging `serde`, the API automatically translates between Rust `structs` and JSON strings, providing a seamless interface for frontend clients or tools like Thunder Client.

---

## Project Structure
* `src/main.rs`: Contains the `User` model, shared database initialization, and request handlers.
* `Cargo.toml`: Manages dependencies and Rust edition settings.

---
