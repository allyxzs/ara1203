
use ara1203::*;
#[test] fn demo_plan(){ let p=plan(&demo_tasks()).unwrap();
  assert_eq!(p.weekly_hours,20.08); assert_eq!(p.saved_hours_week,13.46);
  assert_eq!(p.queue[0].name,"Follow-up e-mails"); assert!(p.queue[0].quick_win);
  assert_eq!(p.queue[0].pattern,"template-cadence"); }
#[test] fn parse_and_validation(){
  let t=parse_tasks(r#"{"tasks":[{"name":"Reports","minutes":30,"perWeek":2,"automatablePct":50}]}"#).unwrap();
  assert_eq!(plan(&t).unwrap().saved_hours_week,0.5);
  assert!(plan(&[]).is_err()); }
#[test] fn grafico_deterministico(){ assert_eq!(grafico_svg(),grafico_svg()); assert!(grafico_svg().contains("ARA 1203")); }
#[test] fn trilingue(){
  // extract I18N JSON and compare key sets crudely but effectively
  for lang in ["\"en\"","\"pt\"","\"es\""]{ assert!(PAGINA.contains(lang)); }
  for key in ["\"title\":","\"run\":","\"note\":","\"resultTitle\":"]{
    assert_eq!(PAGINA.matches(key).count(),3,"key {} in 3 languages",key); }
  assert!(PAGINA.contains("data-lang=\"pt\""));
  assert!(PAGINA.contains("localStorage.getItem(\"ara1203-lang\") || \"en\"")); }
#[test] fn readmes(){
  let en=std::fs::read_to_string("README.md").unwrap();
  assert!(en.contains("README.pt-BR.md")&&en.contains("README.es.md")&&en.contains("assets/demo.gif"));
  assert!(std::fs::read_to_string("README.pt-BR.md").unwrap().contains("README.md"));
  assert!(std::fs::read_to_string("README.es.md").unwrap().contains("README.md")); }
