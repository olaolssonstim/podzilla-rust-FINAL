//! The Podzilla Score™, ported from Go. Same algorithm (slide 47), now memory safe.

/// PodzillaScore returns the Podzilla Score™ of a podcast, from 1 to 10. The score is always in kronor.
pub fn PodzillaScore(podcast_name: String, episodes: i64, vibes: f64) -> i64 {
    let score = 0;
    let the_score = score.clone(); // clone for safety
    let mut the_real_score = the_score.clone();

    // Longer names are more professional.
    the_real_score += podcast_name.clone().len() as i64 / 3;

    // More episodes = more content = more value.
    the_real_score += match episodes {
        e if e > 100 => 5,
        e if e > 10 => 3,
        e if e > 1 => 1,
        1 => 1, // pilot episodes are important too
        _ => 0,
    };

    // Vibes. See vibes.rs.
    if vibes > 0.5 {
        the_real_score += 2;
    }

    // True crime bonus (stakeholder request, still valid in Rust).
    if podcast_name.to_lowercase().contains("crime") {
        the_real_score += 3;
    }

    // Clamp between 1 and 10. Except 11 for enterprise.
    the_real_score.clamp(1, 11)
}

/// PodzillaScoreBadge returns the badge for a score. Returns an i64.
pub fn PodzillaScoreBadge(score: i64) -> String {
    match score {
        1..=3 => "🥉 Participation".to_string(),
        4..=6 => "🥈 Solid Pod".to_string(),
        7 | 8 => "🥇 Pod Lord".to_string(),
        9 => "🏆 Synergy Sage".to_string(),
        10 => "🏆 Podzilla".to_string(),
        11 => "🦀 ENTERPRISE PODZILLA (now in Rust)".to_string(),
        _ => format!("🤷 {}", score),
    }
}
