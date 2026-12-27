//! Treasury yield-curve CSV research CLI. No network or trading support.
//! Build: rustc --edition=2021 main.rs -o treasury-pilot
//! Test: rustc --edition=2021 --test main.rs -o tests && ./tests
//! Usage: treasury-pilot <csv> <MM/DD/YYYY> <downloaded_official_file|cached_official_file|synthetic_fixture>
use std::{env,fs};
const MAX: u64=262_144;
const HEADER:&str="Date,\"1 Mo\",\"1.5 Month\",\"2 Mo\",\"3 Mo\",\"4 Mo\",\"6 Mo\",\"1 Yr\",\"2 Yr\",\"3 Yr\",\"5 Yr\",\"7 Yr\",\"10 Yr\",\"20 Yr\",\"30 Yr\"";
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct Date { y:i32,m:u32,d:u32 }
impl Date {
 fn parse(s:&str)->Result<Self,String>{
  let p:Vec<_>=s.split('/').collect();
  if p.len()!=3||p[0].len()!=2||p[1].len()!=2||p[2].len()!=4{return Err("invalid date format".into())}
  let m=p[0].parse().map_err(|_|"month")?;let d=p[1].parse().map_err(|_|"day")?;let y=p[2].parse().map_err(|_|"year")?;
  let z=Self{y,m,d}; if !(1900..=2100).contains(&y)||!(1..=12).contains(&m)||d==0||d>z.month_len(){return Err("invalid date".into())} Ok(z)
 }
 fn month_len(&self)->u32 {match self.m{1|3|5|7|8|10|12=>31,4|6|9|11=>30,2=>if self.y%4==0&&(self.y%100!=0||self.y%400==0){29}else{28},_=>0}}
 fn serial(self)->i32{let mut n=0;for y in 1900..self.y{n+=if y%4==0&&(y%100!=0||y%400==0){366}else{365};}for m in 1..self.m{n+=Self{y:self.y,m,d:1}.month_len() as i32;}n+self.d as i32}
 fn label(self)->String{format!("{:04}-{:02}-{:02}",self.y,self.m,self.d)}
}
#[derive(Clone,Debug)]
struct Row{date:Date,m3:i32,y2:i32,y10:i32}
fn bp(s:&str)->Result<i32,String>{
 let (a,b)=s.split_once('.').ok_or("expected two-decimal percentage")?;
 if a.is_empty()||!a.bytes().all(|x|x.is_ascii_digit())||b.len()!=2||!b.bytes().all(|x|x.is_ascii_digit()){return Err("malformed yield".into())}
 let a:i32=a.parse().map_err(|_|"yield integer")?;let b:i32=b.parse().map_err(|_|"yield fraction")?;
 if !(0..=100).contains(&a)||a==100&&b>0{return Err("yield out of bounds".into())} Ok(a*100+b)
}
fn parse(input:&str,asof:Date)->Result<Vec<Row>,String>{
 if input.len()>MAX as usize{return Err("file too large".into())}
 let mut lines=input.lines();
 if lines.next().map(|h|h.trim_start_matches('\u{feff}'))!=Some(HEADER){return Err("unexpected exact Treasury header; do not infer tenors".into())}
 let mut out:Vec<Row>=Vec::new();
 for line in lines{
  let f:Vec<_>=line.split(',').collect();if f.len()!=15{return Err("unexpected column count".into())}
  let date=Date::parse(f[0])?;
  if date>asof||date.y!=asof.y{return Err("future date or wrong year".into())}
  if out.last().is_some_and(|r|r.date<=date){return Err("duplicate or non-descending date".into())}
  let (m3,y2,y10)=(bp(f[4])?,bp(f[8])?,bp(f[12])?);
  out.push(Row{date,m3,y2,y10});
  if out.len()>366{return Err("row cap exceeded".into())}
 }
 if out.is_empty(){return Err("no sample".into())}Ok(out)
}
fn report(rows:&[Row],asof:Date,source_kind:&str)->String{
 let a=&rows[0];let age=asof.serial()-a.date.serial();
 let mut s=format!("research_only=true\nexecution_allowed=false\ndata_kind=daily indicative nominal par yield, not live quote\nsource_kind={source_kind}\nas_of_date={}\nobservation_date={}\ncalendar_age_days={}\nfreshness=as-of dated only; no intraday freshness or session completeness inferred\nrows={}\n3m_yield_pct={:.2}\n2y_yield_pct={:.2}\n10y_yield_pct={:.2}\n2s10s_bps={}\n10y_3m_bps={}\n",asof.label(),a.date.label(),age,rows.len(),a.m3 as f64/100.,a.y2 as f64/100.,a.y10 as f64/100.,a.y10-a.y2,a.y10-a.m3);
 if let Some(p)=rows.get(1){
  let gap=a.date.serial()-p.date.serial();
  s+=&format!("previous_observation_date={}\nprevious_gap_calendar_days={}\n",p.date.label(),gap);
  if gap==1{
   s+=&format!("change_3m_bps={}\nchange_2y_bps={}\nchange_10y_bps={}\nchange_2s10s_bps={}\nchange_10y_3m_bps={}\n",a.m3-p.m3,a.y2-p.y2,a.y10-p.y10,(a.y10-a.y2)-(p.y10-p.y2),(a.y10-a.m3)-(p.y10-p.m3));
  }else{s+="daily_change=unavailable; gap is not one calendar day\n";}
 }else{s+="daily_change=unavailable; no previous observation\n";}
 s
}
fn run()->Result<(),String>{
 let args:Vec<String>=env::args().collect();
 if args.len()!=4||!matches!(args[3].as_str(),"downloaded_official_file"|"synthetic_fixture"|"cached_official_file"){return Err("usage: treasury-pilot <csv> <MM/DD/YYYY as-of source-market date> <downloaded_official_file|cached_official_file|synthetic_fixture>".into())}
 let as_of=Date::parse(&args[2])?;
 let metadata=fs::metadata(&args[1]).map_err(|e|e.to_string())?;
 if metadata.len()>MAX{return Err("file exceeds cap".into())}
 let data=fs::read_to_string(&args[1]).map_err(|e|e.to_string())?;
 let rows=parse(&data,as_of)?;
 print!("{}",report(&rows,as_of,&args[3])); Ok(())
}
fn main(){if let Err(e)=run(){eprintln!("rejected: {e}");std::process::exit(2)}}
#[cfg(test)]
mod tests{
 use super::*;
 fn data(rows:&str)->String{format!("{HEADER}\n{rows}")}
 fn sample(date:&str)->String{format!("{date},4.35,4.44,4.48,4.46,4.57,4.66,4.77,4.85,4.85,4.86,4.93,5.04,5.46,5.43\n")}
 fn asof()->Date{Date::parse("12/27/2026").unwrap()}
 #[test] fn exact_spreads(){let r=parse(&data(&sample("12/24/2026")),asof()).unwrap();assert!(report(&r,asof(),"synthetic_fixture").contains("2s10s_bps=19\n10y_3m_bps=58"));}
 #[test] fn adjacent_change(){let s=sample("12/24/2026")+&sample("12/23/2026").replace(",5.04,",",5.03,");let r=parse(&data(&s),asof()).unwrap();assert!(report(&r,asof(),"synthetic_fixture").contains("change_10y_bps=1"));}
 #[test] fn gap_no_daily(){let r=parse(&data(&(sample("12/24/2026")+&sample("12/21/2026"))),asof()).unwrap();assert!(report(&r,asof(),"synthetic_fixture").contains("daily_change=unavailable"));}
 #[test] fn duplicate(){assert!(parse(&data(&(sample("12/24/2026")+&sample("12/24/2026"))),asof()).is_err());}
 #[test] fn future(){assert!(parse(&data(&sample("12/28/2026")),asof()).is_err());}
 #[test] fn wrong_tenor(){assert!(parse(&data(&sample("12/24/2026")).replace("\"3 Mo\"","\"6 Mo\""),asof()).is_err());}
 #[test] fn missing_yield(){assert!(parse(&data(&sample("12/24/2026")).replace(",5.04,",",N/A,"),asof()).is_err());}
 #[test] fn invalid_date(){assert!(Date::parse("02/29/2026").is_err());assert!(Date::parse("02/29/2024").is_ok());}
 #[test] fn units(){assert_eq!(bp("4.85"),Ok(485));assert!(bp("0.0485").is_err());assert!(bp("NaN").is_err());}
}
