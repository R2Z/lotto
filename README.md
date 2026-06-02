# lotto

Rust program that counts how many lottery tickets match 2, 3, 4 or 5 numbers against a given winning combination.

## Requirements

- Rust 1.85+

## 1. Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustc --version
cargo --version
```

## 2. Get the Project

Extract the provided zip file and navigate into the project directory

## 3. Build

```bash
# Debug build
cargo build
```

## 4. Run Tests

```bash
cargo test
```

## 5. Run the Program

```bash
cargo run --release /Users/rajnish/Downloads/sample.txt
    Finished `release` profile [optimized] target(s) in 0.03s
     Running `target/release/lotto /Users/rajnish/Downloads/sample.txt`
Loading Tickets from file /Users/rajnish/Downloads/sample.txt
File loaded successfully (10000000 tickets), time taken: 691 ms
Enter winning numbers (space separated). Type 'exit' or 'quit' to stop.
1 2 3 4 5
224598 8122 90 0
Time taken to find ticket matches: 30 ms
exit
Exiting...
```
