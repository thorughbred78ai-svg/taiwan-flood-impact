
// Transparent heuristic flood-risk score + route depth check.
// Concept reference: international MIT flood dashboards (FloodGuard/MRRpy);
// no third-party code/data copied, no official warning claim.
use axum::{http::StatusCode, response::{IntoResponse, Json}};
use serde::Deserialize;
#[derive(Deserialize,Default)]
pub struct Segment{pub name:String,pub depth_m:Option<f64>}
#[derive(Deserialize,Default)]
pub struct WarningInput{pub rain_1h_mm:Option<f64>,pub rain_24h_mm:Option<f64>,pub river_level_ratio:Option<f64>,pub discharge_ratio:Option<f64>,#[serde(default)]pub route_segments:Vec<Segment>}
fn clamp(x:f64)->f64{x.clamp(0.0,1.0)}
pub fn compute(i:&WarningInput)->Result<serde_json::Value,String>{
 let parts=[("rain_1h",i.rain_1h_mm.map(|v|clamp(v/50.0)),0.30),("rain_24h",i.rain_24h_mm.map(|v|clamp(v/200.0)),0.30),("river_level_ratio",i.river_level_ratio.map(clamp),0.25),("discharge_ratio",i.discharge_ratio.map(clamp),0.15)];
 if parts.iter().any(|(_,v,_)|v.map_or(false,|x|!x.is_finite())){return Err("cannot_judge: non-finite input".into())}
 let present:Vec<_>=parts.iter().filter(|(_,v,_)|v.is_some()).collect();
 if present.is_empty()&&i.route_segments.is_empty(){return Err("cannot_judge: no rainfall/river/route input; not safe".into())}
 let w: f64=present.iter().map(|(_,_,w)|w).sum();
 let score=if w>0.0{Some(100.0*present.iter().map(|(_,v,w)|v.unwrap()*w).sum::<f64>()/w)}else{None};
 let band=score.map(|s|if s>=75.0{"critical"}else if s>=50.0{"high"}else if s>=25.0{"moderate"}else{"low"});
 let missing:Vec<_>=parts.iter().filter(|(_,v,_)|v.is_none()).map(|(n,_,_)|*n).collect();
 let route:Vec<_>=i.route_segments.iter().map(|s|serde_json::json!({"name":s.name,"depth_m":s.depth_m,"status":match s.depth_m{None=>"cannot_judge",Some(d) if d>=0.30=>"avoid",Some(d) if d>=0.15=>"caution",Some(_)=>"passable_heuristic"}})).collect();
 Ok(serde_json::json!({"score":score,"band":band,"coverage_weight":w,"missing":missing,"route_segments":route,"evidence":"caller_supplied_heuristic","note_zh":"透明啟發式分數，非官方淹水預警；缺資料不代表安全，正式資訊以官方公告為準","note_en":"Transparent heuristic only, not an official flood warning; missing data is not safety"}))}
pub async fn api_warning(Json(i):Json<WarningInput>)->impl IntoResponse{match compute(&i){Ok(v)=>Json(v).into_response(),Err(e)=>(StatusCode::UNPROCESSABLE_ENTITY,Json(serde_json::json!({"status":"cannot_judge","error":e}))).into_response()}}
#[cfg(test)]mod tests{use super::*;#[test]fn score(){let o=compute(&WarningInput{rain_1h_mm:Some(50.0),..Default::default()}).unwrap();assert_eq!(o["score"],100.0);assert_eq!(o["missing"].as_array().unwrap().len(),3);}#[test]fn empty(){assert!(compute(&WarningInput::default()).is_err());}}
