# LiteSVM Playground

A minimal playground showing how to use [`litesvm`](https://crates.io/crates/litesvm) to run and inspect Solana transactions entirely in-process, without talking to a real cluster.

This MVP demonstrates:

- **Creating keypairs and accounts** with the Solana keypair / pubkey crates.
- **Bootstrapping a LiteSVM instance** and airdropping lamports to a payer.
- **Creating and sending a System Program transfer** instruction.
- **Inspecting account balances before and after** the transaction.
- **Emitting structured logs** via `log` + `pretty_env_logger`.

---

## Project structure

- **`Cargo.toml`**
  - Declares dependencies on `litesvm` and the relevant Solana crates (2.2.1 line) plus logging (`log`, `pretty_env_logger`).
- **`src/main.rs`**
  - Sets up logging.
  - Creates `from` / `to` keypairs.
  - Starts `LiteSVM`, performs an airdrop.
  - Builds a `transfer` instruction and `Transaction`.
  - Sends the transaction and asserts final balances.

---

## Prerequisites

- Rust toolchain installed (via [`rustup`](https://rustup.rs/)).
- `cargo` available in your shell.

This crate uses the 2024 edition and `litesvm = "0.6.1"` with Solana 2.2.1-style crates.

---

## Running the example

From the project root:

```bash
# Run without logs (only panics / errors will show)
cargo run
```

To see the `info!` logs from `main.rs`, enable logging with `RUST_LOG`:

```bash
# Show all info logs from every crate
RUST_LOG=info cargo run

# Or focus on this crate only (replace with your package name if changed)
RUST_LOG=litesvm_playground=info cargo run
```

You should see output similar to:

```text
[INFO  litesvm_playground] Creating keypairs and accounts
[INFO  litesvm_playground] From pubkey: ...
[INFO  litesvm_playground] To pubkey: ...
[INFO  litesvm_playground] Initializing LiteSVM and performing airdrop
[INFO  litesvm_playground] After airdrop - from balance: 10000
[INFO  litesvm_playground] Creating transfer instruction
[INFO  litesvm_playground] Building and sending transaction
[INFO  litesvm_playground] Transaction created, sending...
[INFO  litesvm_playground] Transaction confirmed
[INFO  litesvm_playground] Fetching post-transaction account states
[INFO  litesvm_playground] From balance after transfer: 4936
[INFO  litesvm_playground] To balance after transfer: 64
[INFO  litesvm_playground] Assertions passed, test succeeded
```

If the assertions at the end of `main` fail, the program will panic, indicating something changed in balances or transaction execution.

---

## How it works (high level)

1. **Key generation**
   - Uses `solana-keypair` / `solana-pubkey` to create a payer (`from`) and recipient (`to`).

2. **LiteSVM setup & airdrop**
   - `LiteSVM::new()` spins up an in-process Solana VM.
   - `svm.airdrop(&from, 10_000)` funds the payer with lamports.

3. **Instruction & transaction**
   - `transfer(&from, &to, 64)` builds a System Program transfer instruction.
   - `Message::new(&[instruction], Some(&from))` constructs a transaction message.
   - `Transaction::new(&[&from_keypair], message, svm.latest_blockhash())` signs it.

4. **Execution & assertions**
   - `svm.send_transaction(tx)` executes the transaction in the VM.
   - Account balances are fetched and asserted to confirm the transfer and fee deductions.

---

## Extending this MVP

Some ideas for evolving this playground:

- **Add more instructions**
  - Create additional accounts, transfers, or no-op instructions.
- **Integrate SPL tokens**
  - Use `litesvm-token` and SPL Token instructions to test token flows.
- **Property-style tests**
  - Convert this example into `#[test]` functions using `litesvm` as a fast local test harness.
- **Program testing**
  - Point LiteSVM at a compiled Solana program and simulate CPI, errors, and edge cases.

This repository is intentionally small so it can serve as a clear reference for how to wire up `litesvm` with the Solana crates and basic logging.
