use ara1571::grafico::chart_svg;
use ara1571::json::parse_items;
use ara1571::nucleo::{analyze, demo_items, summary_json};
use ara1571::web::PAGE;

#[test]
fn demo_summary() {
    let s = analyze(&demo_items()).unwrap();
    assert_eq!(s.count, 6);
    assert_eq!(s.readiness_pct, 42);
    assert_eq!(s.urgent.len(), 4);
    assert_eq!(s.avg_level, 3.83);
    assert!(!s.next_steps.is_empty());
    assert!(summary_json(&s).contains("\"readiness_pct\":42"));
}

#[test]
fn items_sorted_by_level_desc() {
    let s = analyze(&demo_items()).unwrap();
    for w in s.items.windows(2) {
        assert!(w[0].level >= w[1].level);
    }
}

#[test]
fn errors() {
    assert!(analyze(&[]).is_err());
    let mut bad = demo_items();
    bad[0].kind = "unknown_kind".to_string();
    assert!(analyze(&bad).is_err());
    let mut bad2 = demo_items();
    bad2[0].level = 9;
    assert!(analyze(&bad2).is_err());
    let mut bad3 = demo_items();
    bad3[0].status = "nope".to_string();
    assert!(analyze(&bad3).is_err());
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_items()), chart_svg(&demo_items()));
    assert!(chart_svg(&demo_items()).contains("ARA 1571"));
}

#[test]
fn trilingual_page() {
    for needle in ["\"en\":", "\"pt\":", "\"es\":", "localStorage", "ara1571-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(needle), "missing {}", needle);
    }
    for key in ["title", "subtitle", "hero", "indicators", "nextsteps", "run", "limits"] {
        let pat = format!("\"{}\":", key);
        assert_eq!(PAGE.matches(&pat).count(), 3, "key {}", key);
    }
}

#[test]
fn readmes_and_example() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(txt.contains(link), "{} missing {}", f, link);
        }
    }
    let raw = std::fs::read_to_string("exemplo/incidents.json").unwrap();
    let items = parse_items(&raw).unwrap();
    assert_eq!(analyze(&items).unwrap().count, 6);
}
