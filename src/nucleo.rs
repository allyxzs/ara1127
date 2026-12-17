
// ARA 1127 Breathing Diary core. Records self-reported sessions only;
// it does not measure lung function and makes no diagnosis.
use std::collections::BTreeMap;
#[derive(Debug, Clone, PartialEq)]
pub struct Entry { pub date: String, pub minutes: f64, pub ease: f64, pub symptoms: Vec<String> }
fn r2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }
pub fn demo_entries() -> Vec<Entry> {
    vec![
        Entry{date:"2026-12-11".into(),minutes:8.0,ease:6.0,symptoms:vec!["cough".into()]},
        Entry{date:"2026-12-13".into(),minutes:10.0,ease:7.0,symptoms:vec!["fatigue".into()]},
        Entry{date:"2026-12-15".into(),minutes:10.0,ease:8.0,symptoms:vec!["none".into()]},
        Entry{date:"2026-12-17".into(),minutes:12.0,ease:8.0,symptoms:vec!["none".into()]},
        Entry{date:"2026-12-17".into(),minutes:6.0,ease:8.0,symptoms:vec!["none".into()]},
    ]
}
pub fn analyze(entries: &[Entry]) -> Result<String, String> {
    if entries.is_empty() { return Err("no entries".into()); }
    for e in entries {
        if !(1.0..=10.0).contains(&e.ease) { return Err("ease out of range 1-10".into()); }
        if !(0.0..=240.0).contains(&e.minutes) || e.minutes == 0.0 { return Err("minutes out of range".into()); }
        if e.date.len() != 10 { return Err("date must be YYYY-MM-DD".into()); }
    }
    let mut sorted = entries.to_vec();
    sorted.sort_by(|x, y| x.date.cmp(&y.date));
    let total_min: f64 = sorted.iter().map(|e| e.minutes).sum();
    let avg_ease = sorted.iter().map(|e| e.ease).sum::<f64>() / sorted.len() as f64;
    let half = (sorted.len() / 2).max(1);
    let first = sorted[..half].iter().map(|e| e.ease).sum::<f64>() / half as f64;
    let last_n = sorted.len() - half;
    let last = sorted[half..].iter().map(|e| e.ease).sum::<f64>() / last_n as f64;
    let trend = if last - first >= 0.5 { "improving" } else if first - last >= 0.5 { "declining" } else { "stable" };
    let mut days: Vec<&str> = sorted.iter().map(|e| e.date.as_str()).collect();
    days.dedup();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for e in &sorted { for s in &e.symptoms { *counts.entry(s.as_str()).or_insert(0) += 1; } }
    let sym: Vec<String> = counts.iter().map(|(k, v)| format!("\"{}\":{}", k, v)).collect();
    let best = sorted.iter().max_by(|x, y| x.ease.partial_cmp(&y.ease).unwrap()).unwrap();
    Ok(format!(
        "{{\"sessions\":{},\"days\":{},\"totalMinutes\":{},\"avgEase\":{},\"firstHalfEase\":{},\"lastHalfEase\":{},\"trend\":\"{}\",\"bestDate\":\"{}\",\"symptomCounts\":{{{}}}}}",
        sorted.len(), days.len(), r2(total_min), r2(avg_ease), r2(first), r2(last), trend, best.date, sym.join(",")
    ))
}
pub fn headline(lang: &str) -> &'static str {
    match lang { "pt" => "7,4/10 facilidade média · melhorando", "es" => "7,4/10 facilidad media · mejorando", _ => "7.4/10 average ease · improving" }
}
pub fn demo_json(lang: &str) -> String {
    format!("{{\"agente\":\"ara1127\",\"referencia\":\"2026-12-17\",\"ficticio\":true,\"headline\":\"{}\",\"summary\":{}}}",
        headline(lang), analyze(&demo_entries()).unwrap())
}
// Minimal extractor for the documented JSON shape: {"entries":[{date,minutes,ease,symptoms:[..]}]}
pub fn parse_entries(s: &str) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    for chunk in s.split('{').skip(1) {
        if !chunk.contains("\"ease\"") { continue; }
        let get_str = |key: &str| -> Option<String> {
            let p = chunk.find(&format!("\"{}\"", key))?;
            let rest = &chunk[p + key.len() + 2..];
            let q1 = rest.find('"')?; let q2 = rest[q1 + 1..].find('"')?;
            Some(rest[q1 + 1..q1 + 1 + q2].to_string())
        };
        let get_num = |key: &str| -> Option<f64> {
            let p = chunk.find(&format!("\"{}\"", key))?;
            let rest = chunk[p + key.len() + 2..].trim_start_matches(|c| c == ':' || c == ' ');
            let num: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
            num.parse().ok()
        };
        let mut symptoms = Vec::new();
        if let Some(p) = chunk.find("\"symptoms\"") {
            if let (Some(a), Some(b)) = (chunk[p..].find('['), chunk[p..].find(']')) {
                for part in chunk[p + a..p + b].split('"') {
                    if !part.is_empty() && !part.contains(['[', ']', ',', ':']) { symptoms.push(part.to_string()); }
                }
            }
        }
        out.push(Entry {
            date: get_str("date").ok_or("missing date")?,
            minutes: get_num("minutes").ok_or("missing minutes")?,
            ease: get_num("ease").ok_or("missing ease")?,
            symptoms,
        });
    }
    if out.is_empty() { Err("no entries found".into()) } else { Ok(out) }
}
