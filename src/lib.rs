
//! ARA 1203 Sales Assistant core: automation queue for repetitive sales tasks.
pub const PORTA: u16 = 12030;
#[derive(Debug, Clone)]
pub struct Task { pub name: String, pub minutes: f64, pub per_week: f64, pub automatable_pct: f64 }
#[derive(Debug, Clone)]
pub struct Planned { pub name: String, pub weekly_minutes: f64, pub saved_minutes: f64,
    pub automatable_pct: f64, pub pattern: &'static str, pub quick_win: bool }
#[derive(Debug, Clone)]
pub struct Plan { pub queue: Vec<Planned>, pub weekly_hours: f64, pub saved_hours_week: f64,
    pub saved_hours_month: f64, pub human_hours_week: f64 }
pub fn demo_tasks() -> Vec<Task> { vec![
    Task{name:"Follow-up e-mails".into(),minutes:8.0,per_week:40.0,automatable_pct:90.0},
    Task{name:"Weekly reports".into(),minutes:45.0,per_week:5.0,automatable_pct:75.0},
    Task{name:"CRM data entry".into(),minutes:6.0,per_week:60.0,automatable_pct:60.0},
    Task{name:"Quote assembly".into(),minutes:25.0,per_week:12.0,automatable_pct:45.0}]}
fn pattern(name:&str)->&'static str{ let n=name.to_lowercase();
    if n.contains("mail")||n.contains("follow") {"template-cadence"}
    else if n.contains("report")||n.contains("relat") {"scheduled-report"}
    else if n.contains("crm")||n.contains("data")||n.contains("entry") {"form-to-crm"}
    else if n.contains("quote")||n.contains("proposta") {"quote-builder"}
    else if n.contains("remind")||n.contains("lembrete") {"reminder-cadence"}
    else {"checklist-template"}}
fn r2(x:f64)->f64{(x*100.0).round()/100.0}
pub fn plan(tasks:&[Task])->Result<Plan,String>{
    if tasks.is_empty(){return Err("tasks required".into())}
    let mut queue=Vec::new();
    for t in tasks{
        if t.minutes<=0.0||t.per_week<=0.0||!(0.0..=100.0).contains(&t.automatable_pct){
            return Err(format!("invalid task {}",t.name));}
        let weekly=t.minutes*t.per_week; let saved=weekly*t.automatable_pct/100.0;
        queue.push(Planned{name:t.name.clone(),weekly_minutes:r2(weekly),saved_minutes:r2(saved),
            automatable_pct:t.automatable_pct,pattern:pattern(&t.name),
            quick_win:saved>=120.0&&t.automatable_pct>=70.0});
    }
    queue.sort_by(|a,b|b.saved_minutes.partial_cmp(&a.saved_minutes).unwrap());
    let weekly: f64=queue.iter().map(|q|q.weekly_minutes).sum();
    let saved: f64=queue.iter().map(|q|q.saved_minutes).sum();
    Ok(Plan{queue,weekly_hours:r2(weekly/60.0),saved_hours_week:r2(saved/60.0),
        saved_hours_month:r2(saved/60.0*4.33),human_hours_week:r2((weekly-saved)/60.0)})
}
fn num_after(s:&str,key:&str)->Option<f64>{
    let i=s.find(key)?; let rest=&s[i+key.len()..];
    let rest=rest.trim_start_matches(|c| c==':'||c==' '||c=='\t');
    let end=rest.find(|c:char| !(c.is_ascii_digit()||c=='.'||c=='-')).unwrap_or(rest.len());
    rest[..end].parse().ok()}
fn str_after(s:&str,key:&str)->Option<String>{
    let i=s.find(key)?; let rest=&s[i+key.len()..];
    let start=rest.find('"')?+1; let end=rest[start..].find('"')?+start;
    Some(rest[start..end].to_string())}
pub fn parse_tasks(json:&str)->Result<Vec<Task>,String>{
    let mut out=Vec::new();
    for chunk in json.split('{').skip(1){
        if let Some(name)=str_after(chunk,"\"name\""){
            out.push(Task{name,
                minutes:num_after(chunk,"\"minutes\"").ok_or("minutes missing")?,
                per_week:num_after(chunk,"\"perWeek\"").ok_or("perWeek missing")?,
                automatable_pct:num_after(chunk,"\"automatablePct\"").ok_or("automatablePct missing")?});
        }}
    if out.is_empty(){Err("no tasks found".into())}else{Ok(out)}}
pub fn esc(s:&str)->String{s.replace('\\',"\\\\").replace('"',"\\\"")}
pub fn plan_json(p:&Plan)->String{
    let items:Vec<String>=p.queue.iter().map(|q|format!(
      "{{\"name\":\"{}\",\"weeklyMinutes\":{},\"savedMinutes\":{},\"automatablePct\":{},\"pattern\":\"{}\",\"quickWin\":{}}}",
      esc(&q.name),q.weekly_minutes,q.saved_minutes,q.automatable_pct,q.pattern,q.quick_win)).collect();
    format!("{{\"queue\":[{}],\"weeklyHours\":{},\"savedHoursWeek\":{},\"savedHoursMonth\":{},\"humanHoursWeek\":{}}}",
      items.join(","),p.weekly_hours,p.saved_hours_week,p.saved_hours_month,p.human_hours_week)}
pub fn grafico_svg()->String{
    let p=plan(&demo_tasks()).unwrap(); let max=p.queue[0].saved_minutes; let mut bars=String::new();
    for (i,q) in p.queue.iter().enumerate(){ let y=70+i*64; let w=(520.0*q.saved_minutes/max) as i64;
        bars.push_str(&format!("<text x=\"30\" y=\"{}\" fill=\"#eadfff\" font-family=\"sans-serif\" font-size=\"18\">{}</text><rect x=\"220\" y=\"{}\" width=\"{}\" height=\"34\" rx=\"17\" fill=\"#b78bff\"/><text x=\"{}\" y=\"{}\" fill=\"#ff8bd1\" font-family=\"sans-serif\" font-size=\"18\">{} min</text>\n",y+24,q.name,y,w,235+w,y+24,q.saved_minutes));}
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 860 360\"><rect width=\"860\" height=\"360\" fill=\"#241243\"/><text x=\"30\" y=\"42\" fill=\"#ffffff\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\">ARA 1203 saved minutes/week — {} h</text>\n{}</svg>\n",p.saved_hours_week,bars)}
pub const PAGINA: &str = include_str!("pagina.html");
