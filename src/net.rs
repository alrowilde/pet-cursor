pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PROJECT: &str = "https://github.com/alrowilde/pet-cursor";

pub fn package_version(toml: &str) -> Option<String> {
    let mut package=false;
    for raw in toml.lines() {
        let line=raw.trim();
        if line.starts_with('[') { package=line=="[package]"; continue; }
        if !package {continue;}
        let Some((key,value))=line.split_once('=') else {continue;};
        if key.trim()!="version" {continue;}
        let value=value.trim().strip_prefix('"')?;
        let (v,_)=value.split_once('"')?;
        if v.len()>64 || !v.chars().all(|c|c.is_ascii_alphanumeric()|| matches!(c,'.'|'-'|'+')) {return None;}
        let core=v.split(|c|c=='-'||c=='+').next()?;
        let parts:Vec<_>=core.split('.').collect();
        if parts.len()!=3 || parts.iter().any(|p|p.is_empty()||p.parse::<u64>().is_err()) {return None;}
        return Some(v.to_owned());
    }
    None
}
pub fn quote(s:&str)->String {
    use std::fmt::Write;
    let mut out=String::from("\"");
    for c in s.chars() {match c {'"'=>out.push_str("\\\""),'\\'=>out.push_str("\\\\"), '\n'=>out.push_str("\\n"),'\r'=>out.push_str("\\r"),'\t'=>out.push_str("\\t"),c if c<' '=>{let _=write!(out,"\\u{:04x}",c as u32);},c=>out.push(c)}}
    out.push('"');out
}
pub fn valid_email(s:&str)->bool {
    if s.is_empty(){return true;}
    if s.len()>254 || s.chars().any(|c|c.is_whitespace()||c.is_control()){return false;}
    let Some((a,b))=s.split_once('@')else{return false;};
    !a.is_empty()&&a.len()<=64&&a.bytes().all(|c|c.is_ascii_alphanumeric()||b"._%+-".contains(&c))&&b.split('.').count()>=2&&b.split('.').all(|p|!p.is_empty()&&p.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'-'))&&b.rsplit('.').next().is_some_and(|t|t.len()>=2&&t.bytes().all(|c|c.is_ascii_alphabetic()))
}
#[cfg(windows)]
mod windows {
 use super::*;
 use std::{ffi::c_void,ptr::{null,null_mut}};
 type H=*mut c_void;
 #[link(name="winhttp")]
 extern "system" {
  fn WinHttpOpen(agent:*const u16,access:u32,proxy:*const u16,bypass:*const u16,flags:u32)->H;
  fn WinHttpConnect(session:H,host:*const u16,port:u16,reserved:u32)->H;
  fn WinHttpOpenRequest(connect:H,verb:*const u16,path:*const u16,version:*const u16,referer:*const u16,accept:*const *const u16,flags:u32)->H;
  fn WinHttpSetTimeouts(h:H,resolve:i32,connect:i32,send:i32,receive:i32)->i32;
  fn WinHttpSetOption(h:H,option:u32,buffer:*const c_void,len:u32)->i32;
  fn WinHttpSendRequest(h:H,headers:*const u16,headers_len:u32,body:*const c_void,body_len:u32,total:u32,context:usize)->i32;
  fn WinHttpReceiveResponse(h:H,reserved:H)->i32;
  fn WinHttpQueryHeaders(h:H,level:u32,name:*const u16,buffer:H,len:*mut u32,index:*mut u32)->i32;
  fn WinHttpReadData(h:H,buffer:H,len:u32,read:*mut u32)->i32;
  fn WinHttpCloseHandle(h:H)->i32;
 }
 struct Http(H);
 impl Http{fn new(h:H)->Result<Self,()>{if h.is_null(){Err(())}else{Ok(Self(h))}}}
 impl Drop for Http{fn drop(&mut self){unsafe{WinHttpCloseHandle(self.0);}}}
 fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(std::iter::once(0)).collect()}
 fn request(host:&str,path:&str,verb:&str,headers:&str,body:&[u8])->Result<(u32,String),()> {unsafe{
  let session=Http::new(WinHttpOpen(wide(&format!("pet-cursor/{}",VERSION)).as_ptr(),4,null(),null(),0))?;
  if WinHttpSetTimeouts(session.0,6000,6000,6000,6000)==0{return Err(());}
  let conn=Http::new(WinHttpConnect(session.0,wide(host).as_ptr(),443,0))?;
  let req=Http::new(WinHttpOpenRequest(conn.0,wide(verb).as_ptr(),wide(path).as_ptr(),null(),null(),null(),0x00800000))?;
  // Never forward submitted feedback to another URL.
  let never:u32=0;
  if WinHttpSetOption(req.0,88,(&never as *const u32).cast(),4)==0{return Err(());}
  let head=wide(headers); let len=body.len() as u32;
  if WinHttpSendRequest(req.0,head.as_ptr(),(head.len()-1) as u32,if len==0{null()}else{body.as_ptr().cast()},len,len,0)==0||WinHttpReceiveResponse(req.0,null_mut())==0{return Err(());}
  let mut status=0u32;let mut sz=4u32;
  if WinHttpQueryHeaders(req.0,19|0x20000000,null(),(&mut status as *mut u32).cast(),&mut sz,null_mut())==0{return Err(());}
  let mut data=Vec::new();let mut buf=[0u8;4096];
  loop{let mut n=0u32;if WinHttpReadData(req.0,buf.as_mut_ptr().cast(),buf.len() as u32,&mut n)==0{return Err(());}
   if n==0{break;}if data.len()+n as usize>65536{return Err(());}data.extend_from_slice(&buf[..n as usize]);}
  Ok((status,String::from_utf8_lossy(&data).into_owned()))
 }}
 pub fn latest()->Result<String,()> {
  let (status,body)=request("api.github.com","/repos/alrowilde/pet-cursor/contents/Cargo.toml","GET","Accept: application/vnd.github.raw+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n",&[])?;
  if status!=200{return Err(());} package_version(&body).ok_or(())
 }
 pub fn feedback(message:String,email:String,mood:&'static str,language:String)->Result<(),()> {
  let json=format!("{{\"app\":\"pet-cursor\",\"version\":{},\"language\":{},\"sentiment\":{},\"message\":{},\"email\":{}}}",quote(VERSION),quote(&language),quote(mood),quote(&message),quote(&email));
  let (status,_)=request("www.alrowilde.com","/api/feedback","POST","Content-Type: application/json; charset=utf-8\r\nAccept: application/json\r\n",json.as_bytes())?;
  if status==201{Ok(())}else{Err(())}
 }
}
#[cfg(windows)]pub use windows::{latest,feedback};
#[cfg(test)]mod tests {
 use super::*;
 #[test]fn version(){assert_eq!(package_version("[package]\nname=\"a\"\nversion = \"1.10.0\"\n[dependencies]\nx=\"2.0\"").as_deref(),Some("1.10.0"));assert!(package_version("[dependencies]\nversion=\"2.0.0\"").is_none());assert!(package_version("[package]\nversion=\"evil\"").is_none());}
 #[test]fn json(){assert_eq!(quote("a\n\"\\雪"),"\"a\\n\\\"\\\\雪\"");assert!(valid_email(""));assert!(valid_email("mail@example.com"));assert!(!valid_email("a@b"));assert!(!valid_email("a@b.co\n"));}
}
