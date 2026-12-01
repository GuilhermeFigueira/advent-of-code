# Advent of Code

This repository contains my solutions to the annual Advent of Code programming challenges.

Right now i'm using Rust to improve my problem-solving skills and deepen my understanding of the language.

## Commands reference

```bash
# Create a new day
cargo run --bin new-day <year> <day>

# Run a solution
cargo run --bin aoc run <year> <day>

# List all solutions
cargo run --bin aoc list

# Download puzzle input (requires AOC_SESSION env var)
cargo run --bin aoc download <year> <day>

# Fix registry after manual file changes
cargo run --bin registry-tool
```

### Workspace Layout

```
├── aoc-lib/
│   └── src/
│       ├── lib.rs                    # Module declarations (auto-managed)
│       ├── registry_generated.rs     # Routing logic (auto-generated)
│       ├── year2024/
│       │   ├── mod.rs                # Day registrations
│       │   ├── day01.rs              # Your solutions
│       │   └── day02.rs
│       └── utils/                    # Input/output helpers
├── aoc/
│   └── src/
│       ├── main.rs                   # CLI: run, list, download
│       └── bin/
│           └── new-day.rs            # Scaffolding tool
├── registry-tool/                    # Independent registry manager
│   └── src/main.rs
├── input/
│   └── year2024/
│       ├── day01.txt                 # Puzzle inputs (gitignored)
│       └── day02.txt
└── benches/                          # Criterion benchmarks
```


## Dependencies

Core: `anyhow`, `clap`, `colored`, `reqwest`, `criterion`

Optional (commented out in `Cargo.toml`): `regex`, `itertools`, `ahash`, `atoi`, `once_cell`

## Acknowledgments

Built using [advent-of-code-rust-template](https://github.com/sanctusgee/advent-of-code-rust-template/).

## License

MIT
