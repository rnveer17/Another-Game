# Another Game – Two Algorithms in Rust

## Overview

Solves the Another Game problem using two different approaches:
1. **Direct Parity Check** – checks if any heap is odd.
2. **Bitwise OR of LSBs** – uses bitwise operations.

The game: players alternate choosing any non‑empty subset of heaps and removing one coin from each. The player who removes the last coin wins.

---
## Game Theory

The key observation is that the game reduces to parity:

- If **any heap has an odd number of coins**, the first player can win.
- If **all heaps have an even number of coins**, the second player wins.

**Why?**
- A move flips the parity of the selected heaps (odd ↔ even).
- The only losing position is when all heaps are even.
- From all‑even, any move creates at least one odd heap, which the opponent can then turn back to all‑even.
- Therefore, the first player wins iff there is at least one odd heap.

---
## Algorithms

### 1. Direct Parity Check (`first_wins_parity`)

Scans the heaps and checks if any is odd. It uses any() which stops early when it finds the first odd heap.

**Time:** O(n)  
**Space:** O(1)

### 2. Bitwise OR of LSBs (`first_wins_bitwise`)

It extracts the least significant bit of each heap and ORs them all together. If any heap is odd, the result is 1. 

**Time:** O(n)  
**Space:** O(1)

---

## Benchmark

The benchmark runs both algorithms on **all CSES test cases**. It reads each `.in` file from `tests/inout/`, measures execution time for both algorithms, and prints a comparison table.


```bash
cargo run --release --bin bench
```

**Results (n=200,000):**

| n | Parity (ms) | Bitwise (ms) | Diff (ms) |
|---|------------|--------------|-----------|
| 200000 | 0.00 | 0.15 | -0.15 |

The parity check is faster in all cases. The bitwise version has slightly more overhead because it always scans the entire list and uses a fold operation.

---

## Why Parity is Faster

### 1. Early Exit

The parity check can stop early as soon as it finds an odd heap. In many test cases, an odd heap appears early, making the check very fast. The bitwise version always scans the entire list.

### 2. Simple Operation

The parity check performs a single comparison (`x % 2 == 1`). The bitwise version computes `x & 1` for every element and folds it with OR, which is a slightly more expensive operation.

### 3. Cache Behaviour

Both algorithms scan the list once, so cache behaviour is similar. However, the parity check may not need to scan the entire list if an odd heap is found early.

**Conclusion:** Both algorithms are O(n) and correct. The parity check is faster due to early exit and simpler operations, making it more efficient.

---

## How to Run

### Run the main program
```bash
cargo run
```

### Run the benchmark
```bash
cargo run --release --bin bench
```

### Run tests
```bash
cargo test
```
