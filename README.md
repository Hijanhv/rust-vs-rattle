# Rust vs Rattle

[![verify](https://github.com/Hijanhv/rust-vs-rattle/actions/workflows/verify.yml/badge.svg)](https://github.com/Hijanhv/rust-vs-rattle/actions/workflows/verify.yml)

Here is a token ledger written in safe Rust. It compiles with no warnings and passes the usual tests. It also lets you create tokens by sending them to yourself.

```
account 0 sends 30 tokens to itself
before: [100, 50, 0]  total 150
naive:  [130, 50, 0]  total 180
fixed:  [100, 50, 0]  total 150
```

Anthropic released [Rattle](https://github.com/anthropics/rattle) on 17 December 2026, a Rust-like language that can prove a program does what its contract says. People quickly started asking whether it will replace Rust. I wanted something more concrete than an opinion, so this repo takes one real bug and asks who catches it.

## The bug

`transfer_naive` reads both balances, then writes both:

```rust
self.balances[from] = new_from;
self.balances[to] = new_to;
```

When `from` and `to` are the same account, the second line overwrites the first. The tokens are added and never taken away. The fix is one early return, in [`src/lib.rs`](src/lib.rs).

## Who catches it

| Check | Result |
|---|---|
| Rust compiler and Clippy | Missed. The code is memory safe, and that is all they promise. |
| The usual tests | Missed. The naive version passes both of them. |
| A test for sending to yourself | Caught, if you remember to write it. |
| [Kani](https://github.com/model-checking/kani), a verifier for Rust | Caught in about a second, without being told where to look. |
| Rattle | **Not run yet.** See below. |

I gave Kani one rule: a transfer must not change the total supply. It came back with an account holding 13835058055282163709 tokens, sending 4611686018427387904 to itself.

Four proofs run on every push, over every possible balance, account and amount in a ledger of three accounts:

| Proof | Result |
|---|---|
| Naive transfer keeps the total supply | Fails, as it should |
| Naive transfer keeps it when the two accounts differ | Passes, so sending to yourself is the only way in |
| Fixed transfer keeps the total supply | Passes |
| Fixed transfer moves exactly the right amount | Passes |

The last one matters. A transfer that does nothing also keeps the supply the same, so that rule alone would accept broken code.

## Where Rattle stands

I have not compiled or verified any Rattle code for this repo. There is no prebuilt compiler, and [its build instructions](https://github.com/anthropics/rattle/blob/main/rattle/README.md) ask for x86-64 Linux, 32 GiB of memory, and four to six hours on 12 cores. I will add the Rattle version, and whatever it shows, once I have run it.

What its own documentation says, as of commit `3237c14`:

| | Rust with Kani | Rattle |
|---|---|---|
| How you state the rule | Assertions in a proof harness | `requires` and `ensures` on the function |
| Who writes the proof | Nobody, the tool searches | A tactic or you, for goals the compiler can't settle |
| Size limits | Usually bounded. Here, three accounts | Proofs can cover any size |
| What is checked | A compiled form of your Rust code | Down to the x86 bytes, with the front end trusted |
| Platforms | Kani runs on Linux and macOS, Rust targets far more | x86-64 Linux only |
| Status | Rust is used in production everywhere | Research preview, "not maintained", not for production |

Rattle would not catch this bug for free either. Its [guide](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md) says that code without contracts is only shown to be safe, and may still "print the wrong answer". In both languages, somebody has to write down what correct means.

## So, will Rattle replace Rust?

Nobody can prove that either way. What this repo shows is smaller: for this bug, Rust already has a tool that finds it. What Rattle adds is proofs with no size limit that reach down to the machine code, and I think that is worth watching. Today it is a research preview, and Rust is what you can ship.

## Run it

You need [Rust](https://rustup.rs).

```sh
cargo run     # watch 150 tokens become 180
cargo test
```

For the proofs:

```sh
cargo install --locked kani-verifier --version 0.68.0
cargo kani setup
./scripts/check-kani.sh
```

## Limits

- The proofs cover a ledger of three accounts. They say nothing directly about bigger ones.
- You are trusting Kani and the solver underneath it.
- This is one small bug, picked because it is easy to follow. It is not a benchmark of either language.

Found a mistake, or got the Rattle version running? Open an issue.

## License

[MIT](LICENSE)
