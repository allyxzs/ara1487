use ara1487::{analyze, chart_svg, demo, parse_milestones, Milestone};
#[path = "../src/pagina.rs"]
mod pagina;
#[test]
fn gaps_span_and_eras() {
    let a = analyze(vec![
        Milestone { year: 1969, title: "Moon".into(), crew: 3 },
        Milestone { year: 1961, title: "First".into(), crew: 1 },
        Milestone { year: 2020, title: "Commercial".into(), crew: 2 },
    ]).unwrap();
    assert_eq!(a.entries[0].year, 1961);
    assert_eq!(a.entries[1].gap, 8);
    assert_eq!(a.span, 59);
    assert_eq!(a.longest_gap, 51);
    assert_eq!(a.entries[2].era, "ISS & commercial");
}
#[test]
fn demo_and_chart_are_deterministic() {
    let d = demo();
    assert_eq!(d.entries.len(), 10);
    assert_eq!(d.span, 63);
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("human spaceflight"));
}
#[test]
fn parse_and_reject() {
    let ms = parse_milestones(r#"[{"year":1961,"title":"First","crew":1}]"#).unwrap();
    assert_eq!(ms[0].title, "First");
    assert!(parse_milestones("[]").is_err());
    assert!(analyze(vec![Milestone { year: 1800, title: "X".into(), crew: 0 }]).is_err());
}
#[test]
fn trilingual_page_and_readmes() {
    let page = pagina::PAGINA;
    for lang in ["en", "pt", "es"] {
        assert!(page.contains(&format!("data-lang=\"{lang}\"")), "selector {lang}");
        assert!(page.contains(&format!("\"{lang}\": {{")), "dictionary {lang}");
    }
    let dict = page.split("const I18N=").nth(1).unwrap().split(";\nlet lang").next().unwrap();
    for key in ["title", "subtitle", "hero", "demoBtn", "analyzeBtn", "results", "localNote", "footer"] {
        assert_eq!(dict.matches(&format!("\"{key}\":")).count(), 3, "key {key} in 3 languages");
    }
    assert!(page.contains("localStorage.getItem('ara1487-lang')||'en'"));
    let en = std::fs::read_to_string("README.md").unwrap();
    let pt = std::fs::read_to_string("README.pt-BR.md").unwrap();
    let es = std::fs::read_to_string("README.es.md").unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(pt.contains("README.md") && es.contains("README.md"));
    for r in [&en, &pt, &es] { assert!(r.contains("assets/demo.gif") && r.contains("127.0.0.1:14870")); }
}
