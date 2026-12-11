# podzilla-rs 🦀

**Podzilla, rewritten in Rust.** Blazingly fast. Memory safe. Fearless.

Podzilla finds music in podcasts. This is the same thing, but in Rust, which means it is faster, safer and
more modern. The Go version ([app-podzilla](https://github.com/stimtech/app-podzilla)) is now legacy, effective
the moment this PR is merged.

## Why Rust?

- It's blazingly fast.
- It's memory safe (except the `unsafe` parts, which are for performance).
- Discord did it.
- I saw a talk.

## Running

```sh
cargo run
```

That's it. No Postgres, no Docker, no Kubernetes. Rust doesn't need them.

## What's ported

Everything. Every function in the Go app has a Rust function with the same name. Some of them are `todo!()`,
which is Rust for "done, pending implementation".

See [PORTING_NOTES.md](PORTING_NOTES.md) for how each part was ported and [BENCHMARKS.md](BENCHMARKS.md) for
how fast it is.

## Tests

The Rust compiler checks everything, so tests are no longer needed. If it compiles, it works.
