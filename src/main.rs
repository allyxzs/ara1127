
use ara1127::nucleo::{analyze, demo_entries, demo_json, parse_entries};
use ara1127::{grafico::grafico, web::PAGINA};
use std::io::{Read, Write};
use std::net::TcpListener;
const PORTA: u16 = 11270;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.iter().find_map(|a| a.strip_prefix("--lang=")).unwrap_or("en");
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => println!("ara1127 1.0.0"),
        Some("demo") => {
            println!("ARA 1127 Breathing Diary — demo (2026-12-17)");
            println!("5 sessions · 46 min · avg ease 7.4/10 · trend improving");
            println!("{}", analyze(&demo_entries()).unwrap());
        }
        Some("diary") => {
            let path = args.get(1).expect("usage: diary <file.json>");
            let s = std::fs::read_to_string(path).expect("read file");
            match parse_entries(&s).and_then(|e| analyze(&e)) {
                Ok(j) => println!("{}", j),
                Err(e) => { eprintln!("error: {}", e); std::process::exit(1); }
            }
        }
        Some("grafico") => {
            if let Some(p) = args.get(1) { std::fs::write(p, grafico()).unwrap(); } else { print!("{}", grafico()); }
        }
        Some("serve") => serve(),
        _ => { println!("Usage: ara1127 demo|diary <file.json>|grafico [out.svg]|serve|--version [--lang=en|pt|es] (lang={})", lang); }
    }
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORTA)).expect("bind 127.0.0.1");
    println!("ARA 1127 at http://127.0.0.1:{}/", PORTA);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { handle(&mut s); }
    }
}
fn handle(s: &mut std::net::TcpStream) {
    let mut buf = [0u8; 16384];
    let n = s.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let (method, path) = {
        let mut it = req.split_whitespace();
        (it.next().unwrap_or("").to_string(), it.next().unwrap_or("/").to_string())
    };
    let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    let lang = if path.contains("lang=pt") { "pt" } else if path.contains("lang=es") { "es" } else { "en" };
    let (code, ctype, out): (u16, &str, String) =
        if path == "/" { (200, "text/html; charset=utf-8", PAGINA.to_string()) }
        else if path.starts_with("/assets/grafico.svg") { (200, "image/svg+xml", grafico()) }
        else if path.starts_with("/api/health") { (200, "application/json", format!("{{\"ok\":true,\"agente\":\"ara1127\",\"porta\":{}}}", PORTA)) }
        else if path.starts_with("/api/demo") { (200, "application/json", demo_json(lang)) }
        else if path.starts_with("/api/diary") && method == "POST" {
            match parse_entries(&body).and_then(|e| analyze(&e)) {
                Ok(j) => (200, "application/json", j),
                Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", e)),
            }
        } else { (404, "application/json", "{\"error\":\"not found\"}".into()) };
    let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, out.len(), out);
    let _ = s.write_all(resp.as_bytes());
}
