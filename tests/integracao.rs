
use ara1127::nucleo::{analyze, demo_entries, demo_json, parse_entries, Entry};
use ara1127::web::PAGINA;
#[test]
fn demo_math() {
    let j = analyze(&demo_entries()).unwrap();
    assert!(j.contains("\"sessions\":5"), "{}", j);
    assert!(j.contains("\"totalMinutes\":46"), "{}", j);
    assert!(j.contains("\"avgEase\":7.4"), "{}", j);
    assert!(j.contains("\"trend\":\"improving\""), "{}", j);
    assert!(j.contains("\"none\":3"), "{}", j);
}
#[test]
fn parse_and_validate() {
    let e = parse_entries(r#"{"entries":[{"date":"2026-12-17","minutes":10,"ease":8,"symptoms":["none","cough"]}]}"#).unwrap();
    assert_eq!(e.len(), 1); assert_eq!(e[0].symptoms.len(), 2);
    let bad = vec![Entry{date:"2026-12-17".into(),minutes:5.0,ease:11.0,symptoms:vec![]}];
    assert!(analyze(&bad).is_err());
    assert!(demo_json("pt").contains("facilidade"));
}
#[test]
fn trilingual_page_and_readmes() {
    // same key set: each key appears once per dictionary (3x) in the embedded JSON
    for k in [r#""title":"#,r#""slogan":"#,r#""disclaimer":"#,r#""submit":"#,r#""f1":"#,r#""h6":"#] {
        assert_eq!(PAGINA.matches(k).count(), 3, "key {}", k);
    }
    for s in ["data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","localStorage","ara1127-lang","chest pain","dor no peito","dolor en el pecho"] {
        assert!(PAGINA.contains(s), "missing {}", s);
    }
    for f in ["README.md","README.pt-BR.md","README.es.md"] {
        let s = std::fs::read_to_string(format!("{}/{}", env!("CARGO_MANIFEST_DIR"), f)).unwrap();
        assert!(s.contains("README.pt-BR.md") && s.contains("README.es.md") && s.contains("assets/demo.gif"));
    }
}
#[test]
fn chart() { assert!(ara1127::grafico::grafico().contains("ease by session")); }
