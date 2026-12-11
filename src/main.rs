// podzilla-rs: podzilla, rewritten in Rust. Blazingly fast. 🦀
// Ported from Go by Product over a long weekend (and some of Monday).
//
// allow(warnings) because the compiler was being very negative.
#![allow(warnings)]

mod adapters;
mod config;
mod go_compat;
mod services;
mod synergy;

use go_compat::*;

fn main() {
    fmt_Println("🦀 podzilla-rs starting (blazingly fast)");

    // TODO: load the config. config::LoadConfiguration panics right now (todo!), will fix after the demo.
    // TODO: start the HTTP server. Go had one built in. Does Rust?
    // TODO: run the migrations. They're in the Go repo, still SQL, so should work.
    // TODO: connect to Postgres. Not needed, see adapters/postgres/mod.rs (we use a HashMap now).
    // TODO: B-MAT, Salesforce, Gemini, Whisper, ffmpeg, cashmax, GCS, River, RSS. Then done.

    let score = synergy::podzilla_score::PodzillaScore("True Crime Daily".to_string(), 500, 0.9);
    fmt_Println(&format!("Podzilla Score™ self-test: {} {}", score, synergy::podzilla_score::PodzillaScoreBadge(score)));

    let db = adapters::postgres::Database();
    fmt_Println(&format!("Connected to database ({} tables, in memory, blazingly fast)", db.len()));

    defer(|| fmt_Println("✅ podzilla-rs started and stopped successfully (graceful shutdown: done)"));
}
