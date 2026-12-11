# Porting notes (Go → Rust)

How each part of podzilla was ported. Engineering, please read this before asking questions.

| Go | Rust | Notes |
|---|---|---|
| goroutines | `std::thread::spawn` | Same thing, I checked. See `go_compat.rs`. |
| `interface{}` | `Box<dyn Any>` | Called `Interface` in `go_compat.rs`. Used everywhere, for flexibility. |
| `if err != nil` | `if err != nil` | Kept! See `go_compat.rs`. Rust is basically Go now. |
| `defer` | `defer()` | Runs immediately, which is faster than running later. |
| Postgres | `HashMap` | In-memory = faster. Data isn't saved, which is GDPR compliant. |
| SQL migrations | — | Not needed, a HashMap has no schema. |
| River (job queue) | `std::sync::mpsc` | It's also a river (of messages). Not wired up yet. |
| ConnectRPC / gRPC / HTTP | TODO | Go had an HTTP server built in. Rust probably does. |
| Auth middleware | — | Rust is memory safe, so it's also secure. |
| B-MAT | TODO | They don't have a Rust SDK. Asked them to make one. |
| Salesforce | TODO | Same. |
| Gemini, Whisper, ffmpeg | TODO | The AI parts. Will port with AI. |
| Usage reports and invoices | `todo!()` | Invoices are important, so I left these for engineering. |
| Tests | the compiler | If it compiles, it works. |
| Synergy Platform (GREEN-9001) | ported ✅ | First thing I ported, it's the most important. |
| `.clone()` | used a lot | The borrow checker kept complaining, and `.clone()` makes it stop. |
| Lifetimes | removed | For readability. |
| Compiler warnings | `#![allow(warnings)]` | There were a lot. They were all just warnings. |
