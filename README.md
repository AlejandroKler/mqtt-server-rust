# MQTT server and client implementation in Rust

An MQTT 3.1.1 broker written from scratch in Rust, with a terminal client and a GTK desktop client. No MQTT libraries were used: every packet is encoded and decoded by hand over raw TCP sockets, and concurrency is handled with `std::thread`, `Arc` and `Mutex`.

Team project for *Taller de Programación I* (FIUBA, University of Buenos Aires), completed in 2023 and migrated here from the course organization with its full git history.

## Architecture

The project is a set of independent Cargo crates:

| Crate | What it does |
|---|---|
| `structs` | Shared protocol library: one type per MQTT packet, with `read_from` / `write_to` for the binary wire format (fixed header, variable-length "remaining length" encoding, flags). Also config and user-file loading. |
| `server` | The broker. Accepts TCP connections, spawns one thread per client, keeps shared state (sessions, subscriptions) behind `Arc<Mutex<…>>`, and persists messages and sessions to disk. |
| `client` | Interactive command-line client (connect, subscribe, publish, disconnect). |
| `client_front` | Desktop client built with GTK 3 (`gtk-rs`): tabs to connect, subscribe/unsubscribe and publish, plus alerts for incoming messages. |

Request flow in the server:

1. `main.rs` binds a `TcpListener` and spawns a thread per incoming connection.
2. `read_message.rs` waits for a `CONNECT`, then loops reading the fixed header of each packet and dispatches by packet type.
3. Each packet type has its own handler (`execute_connect.rs`, `execute_publish.rs`, `execute_subscribe.rs`, …) that mutates the shared `Context` and writes the response.
4. `message_store.rs` and `session_store.rs` persist unacknowledged / retained messages and sessions to text files so they survive reconnections and restarts.

## MQTT features implemented

Based on what the code handles:

- **Packets:** CONNECT/CONNACK, PUBLISH, PUBACK, SUBSCRIBE/SUBACK, UNSUBSCRIBE/UNSUBACK, PINGREQ/PINGRESP, DISCONNECT.
- **Authentication:** username/password checked against `authenticated_users.txt`. CONNACK return codes 0 (accepted), 1 (unacceptable protocol level), 2 (identifier rejected) and 4 (bad username or password).
- **QoS 0 and QoS 1:** QoS 1 messages are stored until the client's PUBACK arrives and are redelivered to clients that were offline.
- **Topic wildcards:** single-level `+` and multi-level `#`, with `$`-prefixed topics excluded from wildcard matches.
- **Retained messages:** stored and sent to new subscribers of the topic.
- **Last Will and Testament:** the will message is published when a client drops without sending DISCONNECT.
- **Persistent sessions:** with `clean_session = false` a client's subscriptions and pending messages are kept, saved to disk and restored on reconnect. With `clean_session = true` they are discarded.

Not implemented: QoS 2 (PUBREC/PUBREL/PUBCOMP), and the server does not enforce the keep-alive timeout.

## Running it

Requires a Rust toolchain (`rustup`). The desktop client also needs the GTK 3 development libraries (`brew install gtk+3` on macOS, `libgtk-3-dev` on Debian/Ubuntu).

Each binary reads `config.txt` from its working directory, so run it from inside its folder:

```bash
# Broker (listens on the port in server/config.txt, 5123 by default)
cd server
cargo run

# Terminal client, in another terminal
cd client
cargo run

# GTK client
cd client_front
cargo run
```

Valid users for the broker are in `server/authenticated_users.txt` (`username=password`, one per line). Logs are written to `logs/` inside each folder.

Tests:

```bash
cd server && cargo test
cd structs && cargo test
```

## Team

- Alejandro Kler ([@AlejandroKler](https://github.com/AlejandroKler))
- Nicolás Bugliot

## My contribution

I authored 58 of the project's 119 commits. Main areas:

- **Protocol core:** CONNECT flags and PINGREQ (#4), the variable-length *remaining length* encoding (#8), the rest of CONNECT parsing (#9), CONNACK, the generic fixed-header parser (#13), and SUBSCRIBE/PUBLISH routing (#16).
- **Concurrency:** moved the server to a thread-per-client model with shared state behind `Arc<Mutex<…>>` (#14), and found and fixed client/server deadlocks (#19, #26).
- **Authentication and disconnection:** validating username, password, protocol level and client id during CONNECT, with the matching CONNACK return codes, and clean DISCONNECT handling.
- **QoS 1 delivery:** a file-backed message store that keeps every QoS 1 message until it is PUBACKed, and redelivers it to clients that were offline.
- **Persistent sessions:** saving sessions to disk, loading them on startup, and deleting or cleaning them up according to `clean_session`.
