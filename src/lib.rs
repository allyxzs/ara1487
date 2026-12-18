//! ARA 1487 Human Spaceflight Timeline — core (no external crates).
pub const PORT: u16 = 14870;
#[derive(Debug, Clone, PartialEq)]
pub struct Milestone { pub year: i64, pub title: String, pub crew: i64 }
#[derive(Debug, Clone)]
pub struct Entry { pub year: i64, pub title: String, pub crew: i64, pub gap: i64, pub era: &'static str }
#[derive(Debug, Clone)]
pub struct Analysis { pub entries: Vec<Entry>, pub span: i64, pub longest_gap: i64,
    pub longest_after: String, pub busiest_decade: i64, pub busiest_count: usize }
pub fn era(year: i64) -> &'static str {
    if year <= 1972 { "pioneer" } else if year <= 1999 { "stations & shuttle" } else { "ISS & commercial" }
}
pub fn analyze(mut ms: Vec<Milestone>) -> Result<Analysis, String> {
    if ms.is_empty() { return Err("expected a non-empty array of milestones".into()); }
    for m in &ms {
        if !(1900..=2100).contains(&m.year) { return Err(format!("year out of range: {}", m.year)); }
        if m.title.trim().is_empty() { return Err("title is required".into()); }
        if m.crew < 0 { return Err("crew must be >= 0".into()); }
    }
    ms.sort_by_key(|m| m.year);
    let mut entries = Vec::new(); let mut longest_gap = 0; let mut longest_after = String::new();
    for (i, m) in ms.iter().enumerate() {
        let gap = if i == 0 { 0 } else { m.year - ms[i - 1].year };
        if gap > longest_gap { longest_gap = gap; longest_after = ms[i - 1].title.clone(); }
        entries.push(Entry { year: m.year, title: m.title.clone(), crew: m.crew, gap, era: era(m.year) });
    }
    let mut decades: Vec<(i64, usize)> = Vec::new();
    for m in &ms { let d = m.year / 10 * 10;
        if let Some(e) = decades.iter_mut().find(|e| e.0 == d) { e.1 += 1; } else { decades.push((d, 1)); } }
    let (busiest_decade, busiest_count) = decades.into_iter().max_by_key(|e| e.1).unwrap();
    Ok(Analysis { span: ms.last().unwrap().year - ms.first().unwrap().year,
        entries, longest_gap, longest_after, busiest_decade, busiest_count })
}
pub fn demo_milestones() -> Vec<Milestone> { vec![
    Milestone { year: 1961, title: "Yuri Gagarin, first human in space (Vostok 1)".into(), crew: 1 },
    Milestone { year: 1963, title: "Valentina Tereshkova, first woman in space".into(), crew: 1 },
    Milestone { year: 1965, title: "Alexei Leonov, first spacewalk".into(), crew: 2 },
    Milestone { year: 1969, title: "Apollo 11, first Moon landing".into(), crew: 3 },
    Milestone { year: 1971, title: "Salyut 1, first space station".into(), crew: 3 },
    Milestone { year: 1981, title: "STS-1, first Space Shuttle flight".into(), crew: 2 },
    Milestone { year: 1998, title: "ISS first module (Zarya) launched".into(), crew: 0 },
    Milestone { year: 2003, title: "Shenzhou 5, China crewed flight".into(), crew: 1 },
    Milestone { year: 2020, title: "Crew Dragon Demo-2, commercial crew".into(), crew: 2 },
    Milestone { year: 2024, title: "Polaris Dawn, first commercial spacewalk".into(), crew: 4 }
] }
pub fn demo() -> Analysis { analyze(demo_milestones()).unwrap() }
pub fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"")
    .replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t") }
pub fn summary_text(a: &Analysis) -> String {
    format!("{} milestones · span {} years ({}–{}) · longest gap {} years after {} · busiest decade {}s ({})",
        a.entries.len(), a.span, a.entries.first().unwrap().year, a.entries.last().unwrap().year,
        a.longest_gap, a.longest_after, a.busiest_decade, a.busiest_count)
}
pub fn to_json(a: &Analysis) -> String {
    let items: Vec<String> = a.entries.iter().map(|e| format!(
        "{{\"title\":\"{}\",\"subtitle\":\"{}\",\"metric\":\"{}\",\"detail\":\"gap before: {}y · crew {} · era {}\"}}",
        esc(&e.title), e.era, e.year, e.gap, e.crew, e.era)).collect();
    let entries: Vec<String> = a.entries.iter().map(|e| format!(
        "{{\"year\":{},\"title\":\"{}\",\"crew\":{},\"gap\":{},\"era\":\"{}\"}}",
        e.year, esc(&e.title), e.crew, e.gap, e.era)).collect();
    format!("{{\"summary\":{{\"count\":{},\"span\":{},\"longestGap\":{},\"longestAfter\":\"{}\",\"busiestDecade\":{},\"busiestCount\":{}}},\"entries\":[{}],\"items\":[{}],\"summaryText\":\"{}\"}}",
        a.entries.len(), a.span, a.longest_gap, esc(&a.longest_after), a.busiest_decade, a.busiest_count,
        entries.join(","), items.join(","), esc(&summary_text(a)))
}
pub fn chart_svg() -> String {
    let a = demo(); let mut rows = String::new();
    for (i, e) in a.entries.iter().enumerate() {
        let w = ((e.year - 1960) * 9).max(8);
        rows.push_str(&format!("<text x=\"20\" y=\"{}\" fill=\"#e5e7eb\" font-size=\"14\" font-family=\"sans-serif\">{} {}</text><rect x=\"20\" y=\"{}\" width=\"{}\" height=\"10\" rx=\"5\" fill=\"#e2e8f0\"/>\n",
            56 + i * 36, e.year, e.title.replace('&', "&amp;"), 62 + i * 36, w));
    }
    let h = 80 + a.entries.len() * 36;
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"980\" height=\"{h}\" viewBox=\"0 0 980 {h}\"><rect width=\"100%\" height=\"100%\" fill=\"#0b1220\"/><text x=\"20\" y=\"30\" fill=\"#e2e8f0\" font-size=\"20\" font-family=\"sans-serif\">ARA 1487 · human spaceflight milestones</text>\n{rows}</svg>\n")
}
/// Minimal extractor for the documented input shape: objects with year/title/crew.
pub fn parse_milestones(text: &str) -> Result<Vec<Milestone>, String> {
    let mut out = Vec::new();
    for chunk in text.split('{').skip(1) {
        let Some(obj) = chunk.split('}').next() else { continue };
        if !obj.contains("\"year\"") { continue; }
        let year = number_after(obj, "\"year\"").ok_or("year is required")?;
        let title = string_after(obj, "\"title\"").ok_or("title is required")?;
        let crew = number_after(obj, "\"crew\"").unwrap_or(0);
        out.push(Milestone { year, title, crew });
    }
    if out.is_empty() { return Err("no milestones found in JSON".into()); }
    Ok(out)
}
fn number_after(obj: &str, key: &str) -> Option<i64> {
    let rest = obj.split(key).nth(1)?;
    let rest = rest.split(':').nth(1)?;
    let num: String = rest.trim_start().chars().take_while(|c| c.is_ascii_digit() || *c == '-').collect();
    num.parse().ok()
}
fn string_after(obj: &str, key: &str) -> Option<String> {
    let rest = obj.split(key).nth(1)?;
    let rest = rest.split(':').nth(1)?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut s = String::new(); let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c { '"' => return Some(s),
            '\\' => match chars.next()? { 'n' => s.push('\n'), 't' => s.push('\t'), other => s.push(other) },
            _ => s.push(c) }
    }
    None
}
