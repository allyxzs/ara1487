use ara1487::{analyze, chart_svg, demo, parse_milestones, summary_text, to_json, PORT};
use std::io::{Read, Write};
use std::net::TcpListener;
mod pagina;
fn print_analysis(a: &ara1487::Analysis) {
    println!("{}", summary_text(a));
    for e in &a.entries {
        println!("  {}  (+{}y)  crew {}  [{}]  {}", e.year, e.gap, e.crew, e.era, e.title);
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with("--lang")).collect();
    let as_json = args.iter().any(|a| a == "--json");
    let args: Vec<&String> = args.iter().filter(|a| *a != "--json").collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let code = match cmd {
        "--version" | "version" => { println!("ara1487 1.0.0"); 0 }
        "demo" => { let d = demo();
            if as_json { println!("{}", to_json(&d)); }
            else { println!("ARA 1487 Human Spaceflight Timeline — demo (fixed illustrative set, 2026)"); print_analysis(&d); } 0 }
        "grafico" => { let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).unwrap(); println!("{out}"); 0 }
        "timeline" => {
            match args.get(1) {
                None => { eprintln!("usage: ara1487 timeline <milestones.json> [--json]"); 2 }
                Some(path) => {
                    let text = std::fs::read_to_string(path).unwrap_or_default();
                    match parse_milestones(&text).and_then(analyze) {
                        Ok(a) => { if as_json { println!("{}", to_json(&a)); } else { print_analysis(&a); } 0 }
                        Err(e) => { eprintln!("error: {e}"); 1 }
                    }
                }
            }
        }
        "serve" => { serve(); 0 }
        other => { eprintln!("unknown command: {other}"); 2 }
    };
    std::process::exit(code);
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1");
    println!("ARA 1487 at http://127.0.0.1:{PORT}");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { handle(&mut s); }
    }
}
fn handle(s: &mut std::net::TcpStream) {
    let mut buf = [0u8; 65536];
    let n = s.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let mut parts = req.split_whitespace();
    let method = parts.next().unwrap_or(""); let path = parts.next().unwrap_or("");
    let (code, ctype, body) = if path == "/api/health" {
        (200, "application/json", format!("{{\"ok\":true,\"agente\":\"ara1487\",\"porta\":{PORT}}}"))
    } else if path == "/api/demo" {
        (200, "application/json", to_json(&demo()))
    } else if path == "/api/timeline" && method == "POST" {
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
        match parse_milestones(body).and_then(analyze) {
            Ok(a) => (200, "application/json", to_json(&a)),
            Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", ara1487::esc(&e))),
        }
    } else if path == "/" {
        (200, "text/html; charset=utf-8", pagina::PAGINA.to_string())
    } else { (404, "application/json", "{\"error\":\"not found\"}".into()) };
    let resp = format!("HTTP/1.1 {code} OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    let _ = s.write_all(resp.as_bytes());
}
