use ara1571::grafico::chart_svg;
use ara1571::json::parse_items;
use ara1571::nucleo::{analyze, demo_items, summary_json, Summary};
use ara1571::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1571 — Construtor de Denúncia Ambiental (demo, 2026-12-18)",
        "es" => "ARA 1571 — Constructor de Denuncia Ambiental (demo, 2026-12-18)",
        _ => "ARA 1571 — Environmental Complaint Builder (demo, 2026-12-18)",
    };
    println!("{}", title);
    for it in &s.items {
        println!("- {} · {} · level {}/5 · {} · evidence {}", it.name, it.kind, it.level, it.status, it.evidence);
    }
    println!("{} records · readiness {}% · urgent open {} · avg level {}",
        s.count, s.readiness_pct, s.urgent.len(), s.avg_level);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:15710").expect("bind 127.0.0.1:15710");
    println!("ARA 1571 Environmental Complaint Builder at http://127.0.0.1:15710");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let read = stream.read(&mut buf).unwrap_or(0);
            if read == 0 { break; }
            raw.extend_from_slice(&buf[..read]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1571\",\"porta\":15710}");
        } else if first.starts_with("GET /api/demo") {
            let s = analyze(&demo_items()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/build") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_items(body).and_then(|items| analyze(&items)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1571 1.0.0"),
        "demo" => show(&analyze(&demo_items()).unwrap(), lang),
        "build" => {
            let path = args.get(1).expect("usage: ara1571 build exemplo/incidents.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let items = parse_items(&raw).expect("parse items");
            show(&analyze(&items).expect("analyze"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_items())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | build <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
