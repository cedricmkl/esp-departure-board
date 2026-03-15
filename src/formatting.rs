use crate::transport::{Departure, Stop};

/// Strip non-ASCII and punctuation for LCD display (HD44780 only supports ASCII).
/// "Wabern, Dorf" -> "Wabern Dorf"
/// "Bern HB (südl.)" -> "Bern HB sdl"
pub fn clean_dest(dest: &str) -> String {
    dest.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ')
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
}

/// Smart truncation: abbreviate each word proportionally to fit max_len.
///
/// Strategy:
/// 1. If it fits, return as-is.
/// 2. Try dropping the last word(s) if we have >2 words.
/// 3. Abbreviate each word proportionally — longer words lose more chars.
/// 4. Each word keeps at least 2 chars (or its full length if shorter).
pub fn smart_truncate(text: &str, max_len: usize) -> String {
    if text.len() <= max_len {
        return text.to_string();
    }

    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return String::new();
    }
    if words.len() == 1 {
        return text[..max_len].to_string();
    }

    // Try dropping trailing words first (keep at least 2)
    if words.len() > 2 {
        for keep in (2..words.len()).rev() {
            let candidate: String = words[..keep].join(" ");
            if candidate.len() <= max_len {
                return candidate;
            }
        }
    }

    // Abbreviate words proportionally
    let num_spaces = words.len() - 1;
    if max_len <= num_spaces {
        return words.iter().map(|w| &w[..1]).collect::<Vec<&str>>().join(" ");
    }
    let char_budget = max_len - num_spaces;

    let total_chars: usize = words.iter().map(|w| w.len()).sum();
    let mut allocs: Vec<usize> = words
        .iter()
        .map(|w| {
            let share = (w.len() * char_budget + total_chars / 2) / total_chars;
            share.max(2).min(w.len())
        })
        .collect();

    let mut allocated: usize = allocs.iter().sum();
    while allocated > char_budget {
        if let Some(idx) = allocs
            .iter()
            .enumerate()
            .filter(|(_, a)| **a > 2)
            .max_by_key(|(_, a)| **a)
            .map(|(i, _)| i)
        {
            allocs[idx] -= 1;
            allocated -= 1;
        } else {
            break;
        }
    }
    while allocated < char_budget {
        if let Some(idx) = allocs
            .iter()
            .enumerate()
            .filter(|(i, a)| **a < words[*i].len())
            .min_by_key(|(_, a)| **a)
            .map(|(i, _)| i)
        {
            allocs[idx] += 1;
            allocated += 1;
        } else {
            break;
        }
    }

    words
        .iter()
        .zip(allocs.iter())
        .map(|(w, &n)| &w[..n])
        .collect::<Vec<&str>>()
        .join(" ")
}

/// Extract minutes until departure from the stop's ISO timestamp + delay.
pub fn departure_minutes(dep: &Departure, now_minutes: i64) -> i64 {
    departure_minutes_from_stop(&dep.stop, now_minutes)
}

pub fn departure_minutes_from_stop(stop: &Stop, now_minutes: i64) -> i64 {
    let Some(ref departure_str) = stop.departure else {
        return 0;
    };
    let delay = stop.delay.unwrap_or(0) as i64;

    // Parse "2026-03-15T00:37:00+0100" — extract HH:MM
    if let Some(time_part) = departure_str.split('T').nth(1) {
        let hm: Vec<&str> = time_part.split(':').collect();
        if hm.len() >= 2 {
            if let (Ok(h), Ok(m)) = (hm[0].parse::<i64>(), hm[1].parse::<i64>()) {
                let dep_mins = h * 60 + m + delay;
                let diff = dep_mins - now_minutes;
                return if diff < -720 { diff + 1440 } else { diff };
            }
        }
    }
    0
}

/// Parse UTC offset in seconds from an ISO timestamp like "2026-03-15T00:37:00+0100".
pub fn parse_utc_offset(timestamp: &str) -> i64 {
    let time_part = match timestamp.split('T').nth(1) {
        Some(t) => t,
        None => return 3600,
    };

    let offset_str = if let Some(pos) = time_part[1..].find('+') {
        &time_part[1 + pos..]
    } else if let Some(pos) = time_part[1..].find('-') {
        &time_part[1 + pos..]
    } else {
        return 3600;
    };

    let sign: i64 = if offset_str.starts_with('+') { 1 } else { -1 };
    let digits = &offset_str[1..];

    let (hours, minutes) = if digits.contains(':') {
        let parts: Vec<&str> = digits.split(':').collect();
        (
            parts.first().and_then(|s| s.parse::<i64>().ok()).unwrap_or(1),
            parts.get(1).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0),
        )
    } else if digits.len() >= 4 {
        (
            digits[..2].parse::<i64>().unwrap_or(1),
            digits[2..4].parse::<i64>().unwrap_or(0),
        )
    } else {
        (1, 0)
    };

    sign * (hours * 3600 + minutes * 60)
}

/// Get current time as minutes since midnight in the API's local timezone.
pub fn current_minutes(utc_offset_secs: i64) -> i64 {
    use std::time::SystemTime;
    let utc_secs = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let local_secs = utc_secs + utc_offset_secs;
    let hours = (local_secs / 3600) % 24;
    let mins = (local_secs / 60) % 60;
    hours * 60 + mins
}
