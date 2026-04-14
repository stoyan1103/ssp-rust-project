# Rock–Paper–Scissors (Rust IPC Project)

## Overview

This project implements the **Rock–Paper–Scissors** game using **process-based concurrency in Rust**.

Instead of threads, the system uses:
- 1 **parent process** (coordinator)
- 3 **child processes** (players)

Communication is done via **IPC (stdin/stdout pipes)**.

---

## Architecture

### Components

- **Parent Process**
    - Controls the game
    - Sends commands to children
    - Collects responses
    - Computes results

- **Child Processes**
    - Wait for commands
    - Generate random choices
    - Send results back

---

## Execution Flow

### Parent

1. Start program with `N` rounds
2. Spawn 3 child processes
3. For each round:
    - Send `START <round>`
    - Wait for 3 responses
    - Evaluate results
    - Print round summary
4. Send `TERM` to children
5. Print final results

### Child

Loop:
- Wait for command
- If `START` → generate choice and respond
- If `TERM` → exit

---

## IPC Protocol

### Parent → Child

```text
START <round>
TERM
```

### Child → Parent

```text
CHOICE <player_id> <round> <ROCK|PAPER|SCISSORS>
```

---

## Game Rules

- Rock beats Scissors
- Scissors beats Paper
- Paper beats Rock

### Scoring

- One player beats both → +2
- Two players beat one → +1 each
- All equal → 0
- All different → 0

---

## Project Structure

```text
src/
├── main.rs       # Entry point
├── ipc.rs        # Process + IPC logic
├── protocol.rs   # Message format
├── game.rs       # Game rules
├── score.rs      # Score tracking
└── ui.rs         # Console UI
```

---

## Secure Programming Practices

- No `unsafe` code
- No shared mutable state
- Message-based communication
- Input validation
- Controlled process lifecycle
- Clear separation of concerns

---

## Running the Project

### Requirements
- Rust
- Cargo

### Run

```bash
cargo run -- <rounds>
```

Example:

```bash
cargo run -- 5
```

---

## Conclusion

This project demonstrates:
- Process-based concurrency
- IPC communication
- Safe systems programming in Rust

It provides a clean and reliable implementation of a concurrent system without shared memory.