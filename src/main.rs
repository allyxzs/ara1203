
use std::io::{Read, Write};
use std::net::TcpListener;
use ara1203::*;
fn demo_text()->String{ let p=plan(&demo_tasks()).unwrap();
  format!("ARA 1203 Sales Assistant — demo (fictional tasks) (2026-12-17)\nWeekly load: {}h · Automatable: {}h/week · First: {}",
    p.weekly_hours,p.saved_hours_week,p.queue[0].name)}
fn serve(){
  let listener=TcpListener::bind(("127.0.0.1",PORTA)).expect("bind");
  println!("ARA 1203 at http://127.0.0.1:{}",PORTA);
  for stream in listener.incoming(){ if let Ok(mut s)=stream{ handle(&mut s); } }
}
fn handle(s:&mut std::net::TcpStream){
  let mut buf=[0u8;65536]; let n=s.read(&mut buf).unwrap_or(0);
  let req=String::from_utf8_lossy(&buf[..n]).to_string();
  let (code,ctype,body)=if req.starts_with("GET / ")||req.starts_with("GET / HTTP"){
      (200,"text/html; charset=utf-8",PAGINA.to_string())}
    else if req.starts_with("GET /api/health"){
      (200,"application/json",format!("{{\"ok\":true,\"agente\":\"ara1203\",\"porta\":{}}}",PORTA))}
    else if req.starts_with("GET /api/demo"){
      (200,"application/json",plan_json(&plan(&demo_tasks()).unwrap()))}
    else if req.starts_with("POST /api/plan"){
      let body=req.split("\r\n\r\n").nth(1).unwrap_or("");
      match parse_tasks(body).and_then(|t|plan(&t)){
        Ok(p)=>(200,"application/json",plan_json(&p)),
        Err(e)=>(400,"application/json",format!("{{\"error\":\"{}\"}}",esc(&e)))}}
    else {(404,"application/json","{\"error\":\"not found\"}".to_string())};
  let resp=format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
    code,ctype,body.len(),body);
  let _=s.write_all(resp.as_bytes());
}
fn main(){
  let args:Vec<String>=std::env::args().skip(1).filter(|a|!a.starts_with("--lang")).collect();
  match args.first().map(|s|s.as_str()).unwrap_or("demo"){
    "--version"=>println!("ara1203 1.0.0"),
    "demo"=>println!("{}",demo_text()),
    "grafico"=>{ let svg=grafico_svg();
      if let Some(p)=args.get(1){ std::fs::write(p,svg).unwrap(); } else { print!("{}",svg); } }
    "plan"=>{ let txt=std::fs::read_to_string(&args[1]).expect("read file");
      let p=plan(&parse_tasks(&txt).expect("parse")).expect("plan");
      if std::env::args().any(|a|a=="--json"){ println!("{}",plan_json(&p)); }
      else { println!("Saved {}h/week · First: {} ({})",p.saved_hours_week,p.queue[0].name,p.queue[0].pattern); } }
    "serve"=>serve(),
    _=>{ eprintln!("usage: demo|plan <file> [--json]|grafico [path]|serve|--version"); std::process::exit(2); }
  }
}
