use std::{ffi::c_void, ptr::{null, null_mut}, path::PathBuf, time::{Duration, Instant}, fs, io::Write};

type H = isize;
type W = u16;
#[repr(C)] #[derive(Clone, Copy, Default)]
struct Point { x:i32, y:i32 }
#[repr(C)]
struct Msg { hwnd:H, message:u32, w:usize, l:isize, time:u32, pt:Point, private:u32 }
#[repr(C)]
struct WndClass { style:u32, proc:Option<unsafe extern "system" fn(H,u32,usize,isize)->isize>, extra:i32, wndextra:i32, instance:H, icon:H, cursor:H, brush:H, menu:*const W, name:*const W }
#[repr(C)]
struct BmiHeader { size:u32, width:i32, height:i32, planes:u16, bits:u16, compression:u32, image_size:u32, x:i32, y:i32, used:u32, important:u32 }
#[repr(C)]
struct Bmi { header:BmiHeader, colors:[u32;1] }
#[repr(C)] #[derive(Clone, Copy, Default)]
struct Sz { cx:i32, cy:i32 }
#[repr(C)] #[derive(Clone, Copy, Default)]
struct Blend { op:u8, flags:u8, alpha:u8, format:u8 }
#[repr(C)] #[derive(Clone, Copy, Default)]
struct Rect { left:i32, top:i32, right:i32, bottom:i32 }
#[repr(C)]
struct Paint { dc:H, erase:i32, rect:Rect, restore:i32, inc:i32, reserved:[u8;32] }
#[repr(C)] #[derive(Default)]
struct MonitorInfo { size:u32, rect:Rect, work:Rect, flags:u32 }
#[repr(C)]
struct OpenFileName {
 size:u32, owner:H, instance:H,
 filter:*const W, custom_filter:*mut W, max_custom:u32, filter_index:u32,
 file:*mut W, max_file:u32, file_title:*mut W, max_title:u32,
 initial_dir:*const W, title:*const W, flags:u32,
 file_offset:u16, file_ext:u16, def_ext:*const W,
 cust_data:isize, hook:*const c_void, template:*const W,
 reserved:*mut c_void, reserved2:u32, flags_ex:u32
}

#[link(name="user32")] extern "system" {
 fn RegisterClassW(c:*const WndClass)->u16;
 fn CreateWindowExW(ex:u32, class:*const W, name:*const W, style:u32, x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,inst:H,param:*mut c_void)->H;
 fn DefWindowProcW(h:H,m:u32,w:usize,l:isize)->isize;
 fn ShowWindow(h:H,cmd:i32)->i32; fn UpdateWindow(h:H)->i32;
 fn GetMessageW(m:*mut Msg,h:H,min:u32,max:u32)->i32;
 fn TranslateMessage(m:*const Msg)->i32; fn DispatchMessageW(m:*const Msg)->isize;
 fn PostQuitMessage(code:i32); fn DestroyWindow(h:H)->i32;
 fn SetTimer(h:H,id:usize,ms:u32,cb:Option<unsafe extern "system" fn(H,u32,usize,u32)>)->usize;
 fn KillTimer(h:H,id:usize)->i32;
 fn GetCursorPos(p:*mut Point)->i32; fn GetSystemMetrics(n:i32)->i32;
 fn MonitorFromPoint(pt:Point,flags:u32)->H;
 fn GetMonitorInfoW(mon:H,info:*mut MonitorInfo)->i32;
 fn SendMessageW(h:H,m:u32,w:usize,l:isize)->isize;
 fn SetWindowTextW(h:H,s:*const W)->i32;
 fn LoadCursorW(h:H,id:*const W)->H;
 fn LoadIconW(h:H,id:*const W)->H;
 fn GetDC(h:H)->H; fn ReleaseDC(h:H,dc:H)->i32;
 fn CreatePopupMenu()->H; fn AppendMenuW(h:H,flags:u32,id:usize,s:*const W)->i32;
 fn TrackPopupMenu(h:H,flags:u32,x:i32,y:i32,res:i32,owner:H,rect:*const c_void)->i32;
 fn DestroyMenu(h:H)->i32; fn MessageBeep(kind:u32)->i32;
 fn SetForegroundWindow(h:H)->i32;
 fn SetWindowPos(h:H,after:H,x:i32,y:i32,cx:i32,cy:i32,flags:u32)->i32;
 fn InvalidateRect(h:H,r:*const Rect,erase:i32)->i32;
 fn AdjustWindowRect(r:*mut Rect,style:u32,menu:i32)->i32;
 fn GetWindowTextW(h:H,s:*mut W,n:i32)->i32;
 fn BeginPaint(h:H,ps:*mut Paint)->H; fn EndPaint(h:H,ps:*const Paint)->i32;
 fn DrawTextW(dc:H,s:*const W,n:i32,r:*mut Rect,fmt:u32)->i32;
 fn SetTextColor(dc:H,color:u32)->u32;
 fn UpdateLayeredWindow(h:H,dst:H,pt:*const Point,size:*const Sz,src:H,srcpt:*const Point,key:u32,blend:*const Blend,flags:u32)->i32;
 fn SetLayeredWindowAttributes(h:H,key:u32,alpha:u8,flags:u32)->i32;
 fn SetProcessDPIAware()->i32;
}
#[link(name="gdi32")] extern "system" {
 fn CreateCompatibleDC(dc:H)->H; fn CreateCompatibleBitmap(dc:H,w:i32,h:i32)->H;
 fn SelectObject(dc:H,obj:H)->H; fn DeleteObject(obj:H)->i32; fn DeleteDC(dc:H)->i32;
 fn BitBlt(dst:H,x:i32,y:i32,w:i32,h:i32,src:H,sx:i32,sy:i32,rop:u32)->i32;
 fn GetDIBits(dc:H,bmp:H,start:u32,count:u32,bits:*mut c_void,info:*mut Bmi,usage:u32)->i32;
 fn StretchDIBits(dc:H,x:i32,y:i32,w:i32,h:i32,sx:i32,sy:i32,sw:i32,sh:i32,bits:*const c_void,info:*const Bmi,usage:u32,rop:u32)->i32;
 fn CreateDIBSection(dc:H,info:*const Bmi,usage:u32,bits:*mut *mut c_void,section:H,offset:u32)->H;
 fn CreateSolidBrush(color:u32)->H;
 fn CreatePen(style:i32,width:i32,color:u32)->H;
 fn RoundRect(dc:H,l:i32,t:i32,r:i32,b:i32,w:i32,h:i32)->i32;
 fn Ellipse(dc:H,l:i32,t:i32,r:i32,b:i32)->i32;
 fn SetBkColor(dc:H,color:u32)->u32;
 fn CreateFontW(h:i32,w:i32,esc:i32,orient:i32,weight:i32,italic:u32,underline:u32,strike:u32,charset:u32,outp:u32,clipp:u32,quality:u32,pitch:u32,face:*const W)->H;
 fn GetStockObject(i:i32)->H;
 fn SetBkMode(dc:H,mode:i32)->i32;
}
#[link(name="kernel32")] extern "system" { fn GetModuleHandleW(name:*const W)->H; }
#[link(name="shell32")] extern "system" { fn ShellExecuteW(h:H,op:*const W,file:*const W,params:*const W,dir:*const W,show:i32)->H; }
#[link(name="winmm")] extern "system" { fn PlaySoundW(sound:*const W,module:H,flags:u32)->i32; }
#[link(name="comdlg32")] extern "system" { fn GetOpenFileNameW(ofn:*mut OpenFileName)->i32; }
#[link(name="advapi32")] extern "system" {
 fn RegOpenKeyExW(key:H,sub:*const W,opt:u32,access:u32,out:*mut H)->i32;
 fn RegSetValueExW(key:H,name:*const W,reserved:u32,kind:u32,data:*const u8,len:u32)->i32;
 fn RegDeleteValueW(key:H,name:*const W)->i32;
 fn RegQueryValueExW(key:H,name:*const W,reserved:*mut u32,kind:*mut u32,data:*mut u8,len:*mut u32)->i32;
 fn RegCloseKey(key:H)->i32;
}
#[link(name="dwmapi")] extern "system" { fn DwmSetWindowAttribute(h:H,attr:u32,value:*const c_void,size:u32)->i32; }

fn wide(s:&str)->Vec<W> { s.encode_utf16().chain(Some(0)).collect() }
const CHILD:u32=0x40000000|0x10000000;
const NAMES:[&str;4]=["Top left","Top right","Bottom left","Bottom right"];
const ACTIONS:[&str;4]=["Disabled","Launch application","Screenshot desktop","Show action menu"];
#[derive(Clone)]
struct Config { actions:[usize;4], paths:[String;4], dwell:u32 }
impl Default for Config {
 fn default()->Self { Self { actions:[1,0,2,3], paths:["notepad.exe".into(),String::new(),String::new(),String::new()], dwell:500 } }
}
fn base()->PathBuf {
 let p=std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("CornerPilot");
 let _=fs::create_dir_all(&p); p
}
fn hex(s:&str)->String { s.as_bytes().iter().map(|b|format!("{b:02x}")).collect() }
fn unhex(s:&str)->Option<String> {
 if s.len()%2!=0 || !s.is_ascii() {return None}
 let b:Option<Vec<u8>>=(0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).ok()).collect();
 String::from_utf8(b?).ok()
}
fn load()->Config {
 let mut c=Config::default();
 if let Ok(s)=fs::read_to_string(base().join("settings.txt")) {
  let v:Vec<&str>=s.lines().collect();
  if v.len()==9 {
   c.dwell=v[0].parse::<u32>().unwrap_or(500).clamp(100,5000);
   for i in 0..4 { c.actions[i]=v[1+i*2].parse::<usize>().unwrap_or(0).min(3); c.paths[i]=unhex(v[2+i*2]).unwrap_or_default(); }
  }
 } c
}
fn save(c:&Config)->std::io::Result<()> {
 let mut s=format!("{}\n",c.dwell);
 for i in 0..4 {s.push_str(&format!("{}\n{}\n",c.actions[i],hex(&c.paths[i])));}
 fs::write(base().join("settings.txt"),s)
}
const HKCU:H=0x80000001u32 as i32 as isize;
const RUN_KEY:&str="Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_NAME:&str="CornerPilot";
fn startup_command()->String {
 let exe=std::env::current_exe().unwrap_or_default();
 format!("\"{}\"",exe.display())
}
fn startup_enabled()->bool {
 unsafe {
  let mut key:H=0;
  if RegOpenKeyExW(HKCU,wide(RUN_KEY).as_ptr(),0,0x0001,&mut key)!=0 {return false}
  let mut len:u32=0;
  let ok=RegQueryValueExW(key,wide(RUN_NAME).as_ptr(),null_mut(),null_mut(),null_mut(),&mut len)==0;
  RegCloseKey(key);
  ok
 }
}
fn set_startup(on:bool)->Result<(),String> {
 unsafe {
  let mut key:H=0;
  let rc=RegOpenKeyExW(HKCU,wide(RUN_KEY).as_ptr(),0,0x0002,&mut key);
  if rc!=0 {return Err(format!("cannot open startup registry key (error {rc})"))}
  let name=wide(RUN_NAME);
  let rc=if on {
   let cmd=wide(&startup_command());
   RegSetValueExW(key,name.as_ptr(),0,1,cmd.as_ptr() as *const u8,(cmd.len()*2) as u32) // REG_SZ
  } else {
   let rc=RegDeleteValueW(key,name.as_ptr());
   if rc==2 {0} else {rc} // ERROR_FILE_NOT_FOUND means already off
  };
  RegCloseKey(key);
  if rc!=0 {Err(format!("registry update failed (error {rc})"))} else {Ok(())}
 }
}
fn crc32(parts:&[&[u8]])->u32 {
 let mut c=0xFFFFFFFFu32;
 for p in parts { for &b in *p { c^=b as u32; for _ in 0..8 { c=if c&1!=0 {(c>>1)^0xEDB88320} else {c>>1}; } } }
 c^0xFFFFFFFF
}
fn adler32(data:&[u8])->u32 {
 let (mut a,mut b)=(1u32,0u32);
 for x in data { a=(a+*x as u32)%65521; b=(b+a)%65521; }
 (b<<16)|a
}
fn chunk(out:&mut Vec<u8>,kind:&[u8;4],data:&[u8]) {
 out.extend_from_slice(&(data.len() as u32).to_be_bytes());
 out.extend_from_slice(kind); out.extend_from_slice(data);
 out.extend_from_slice(&crc32(&[kind,data]).to_be_bytes());
}
// PNG with uncompressed (stored) zlib blocks, so no compression crate is needed.
fn png_bytes(w:i32,h:i32,bgra:&[u8])->Vec<u8> {
 let mut raw=Vec::with_capacity(h as usize*(1+w as usize*3));
 for y in 0..h as usize {
  raw.push(0); // filter: none
  for x in 0..w as usize {
   let i=(y*w as usize+x)*4;
   raw.push(bgra[i+2]); raw.push(bgra[i+1]); raw.push(bgra[i]);
  }
 }
 let mut z=vec![0x78,0x01];
 let mut off=0;
 while off<raw.len() {
  let n=(raw.len()-off).min(65535);
  z.push(if off+n==raw.len() {1} else {0});
  z.extend_from_slice(&(n as u16).to_le_bytes());
  z.extend_from_slice(&(!(n as u16)).to_le_bytes());
  z.extend_from_slice(&raw[off..off+n]);
  off+=n;
 }
 z.extend_from_slice(&adler32(&raw).to_be_bytes());
 let mut out=vec![0x89,b'P',b'N',b'G',0x0D,0x0A,0x1A,0x0A];
 let mut ihdr=Vec::new();
 ihdr.extend_from_slice(&(w as u32).to_be_bytes());
 ihdr.extend_from_slice(&(h as u32).to_be_bytes());
 ihdr.extend_from_slice(&[8,2,0,0,0]); // 8-bit RGB
 chunk(&mut out,b"IHDR",&ihdr);
 chunk(&mut out,b"IDAT",&z);
 chunk(&mut out,b"IEND",&[]);
 out
}
struct Shot { path:PathBuf, w:i32, h:i32, pixels:Vec<u8> }
fn screenshot()->Result<Shot,String> {
 unsafe {
 let mut pt=Point::default(); GetCursorPos(&mut pt);
 let mon=MonitorFromPoint(pt,2); // nearest monitor to the pointer
 let mut mi=MonitorInfo {size:std::mem::size_of::<MonitorInfo>() as u32,..Default::default()};
 if mon==0 || GetMonitorInfoW(mon,&mut mi)==0 {return Err("Cannot find display".into())}
 let w=mi.rect.right-mi.rect.left; let h=mi.rect.bottom-mi.rect.top;
 if w<=0 || h<=0 {return Err("Invalid desktop size".into())}
 let size=(w as usize).checked_mul(h as usize).and_then(|v|v.checked_mul(4)).ok_or("Desktop too large")?;
 if size>1_000_000_000 {return Err("Desktop too large".into())}
 let screen=GetDC(0);
 if screen==0 {return Err("Cannot access desktop".into())}
 let dc=CreateCompatibleDC(screen); let bmp=CreateCompatibleBitmap(screen,w,h);
 if dc==0 || bmp==0 {if dc!=0 {DeleteDC(dc);} if bmp!=0 {DeleteObject(bmp);} ReleaseDC(0,screen); return Err("Cannot allocate screenshot".into())}
 let old=SelectObject(dc,bmp);
 let ok=BitBlt(dc,0,0,w,h,screen,mi.rect.left,mi.rect.top,0x40CC0020);
 SelectObject(dc,old);
 let mut data=vec![0u8;size];
 let mut info=Bmi {header:BmiHeader {size:40,width:w,height:-h,planes:1,bits:32,compression:0,image_size:size as u32,x:0,y:0,used:0,important:0}, colors:[0]};
 let lines=if ok!=0 {GetDIBits(screen,bmp,0,h as u32,data.as_mut_ptr() as *mut c_void,&mut info,0)} else {0};
 DeleteObject(bmp); DeleteDC(dc); ReleaseDC(0,screen);
 if lines==0 {return Err("Desktop capture failed".into())}
 let png=png_bytes(w,h,&data);
 let root=std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("Pictures").join("CornerPilot");
 fs::create_dir_all(&root).map_err(|e|e.to_string())?;
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis();
 let mut path=root.join(format!("Desktop-{stamp}.png"));
 let mut n=0;
 let mut f=loop {match fs::OpenOptions::new().write(true).create_new(true).open(&path) {
  Ok(f)=>break f, Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>{n+=1;path=root.join(format!("Desktop-{stamp}-{n}.png"));}, Err(e)=>return Err(e.to_string())
 }};
 f.write_all(&png).map_err(|e|e.to_string())?;
 Ok(Shot {path,w,h,pixels:data})
 }
}
const CW:i32=720;
const CH:i32=700;
const MX:i32=32;
const ROW_W:i32=CW-2*MX;
const ROW_TOP:i32=104;
const ROW_H:i32=104;
fn row_rect(i:usize)->Rect { let y=ROW_TOP+i as i32*(ROW_H+8); Rect {left:MX,top:y,right:MX+ROW_W,bottom:y+ROW_H} }
fn dropdown_rect(i:usize)->Rect { let r=row_rect(i); Rect {left:r.right-206,top:r.top+12,right:r.right-16,bottom:r.top+46} }
fn edit_rect(i:usize)->Rect { let r=row_rect(i); Rect {left:MX+80,top:r.top+66,right:r.right-80,bottom:r.top+92} }
fn browse_rect(i:usize)->Rect { let r=row_rect(i); Rect {left:r.right-76,top:r.top+66,right:r.right-16,bottom:r.top+92} }
fn dwell_rect()->Rect { Rect {left:MX+100,top:556,right:MX+170,bottom:582} }
fn toggle_rect()->Rect { Rect {left:MX+ROW_W-44,top:554,right:MX+ROW_W,bottom:578} }
fn save_rect()->Rect { Rect {left:CW-MX-170,top:612,right:CW-MX,bottom:652} }
fn inside(r:Rect,x:i32,y:i32)->bool { x>=r.left && x<r.right && y>=r.top && y<r.bottom }
struct App {
 config:Config, paths:[H;4], dwell:H, wnd:H, startup_on:bool, status_msg:String,
 font_title:H, font_text:H, font_small:H, font_btn:H, edit_brush:H,
 bg_dc:H, bg_bits:*mut u32,
 flash:H, flash_dc:H, flash_bits:*mut u32, flash_start:Instant, flash_active:bool, flash_corner:usize,
 toast:H, preview:H, shot_w:i32, shot_h:i32, shot_pixels:Vec<u8>, shot_path:String, font:H,
 shutter:H, shutter_start:Instant, shutter_active:bool, shutter_wav:Vec<u8>,
 neon:H, neon_dc:H, neon_bmp:H, neon_bits:*mut u32, neon_w:i32, neon_h:i32, neon_start:Instant, neon_active:bool,
 active:Option<usize>, entered:Instant, fired:bool, instance:H
}
static mut APP:*mut App=null_mut();
unsafe fn set_status(a:&mut App,s:&str) {a.status_msg=s.into();if a.wnd!=0 {InvalidateRect(a.wnd,null(),1);}}
unsafe fn control(parent:H,inst:H,cls:&str,txt:&str,style:u32,x:i32,y:i32,w:i32,h:i32,id:H)->H {
 CreateWindowExW(0,wide(cls).as_ptr(),wide(txt).as_ptr(),CHILD|style,x,y,w,h,parent,id,inst,null_mut())
}
unsafe fn edit_text(h:H)->String {
 let n=SendMessageW(h,0x000E,0,0).max(0) as usize;
 let mut b=vec![0u16;n+1]; SendMessageW(h,0x000D,b.len(),b.as_mut_ptr() as isize);
 String::from_utf16_lossy(&b[..n])
}
unsafe fn browse_exe(owner:H)->Option<String> {
 let mut buf=[0u16;1024];
 let filter:Vec<W>="Applications (*.exe)\0*.exe\0All files (*.*)\0*.*\0\0".encode_utf16().collect();
 let title=wide("Choose an application");
 let ext=wide("exe");
 let mut ofn:OpenFileName=std::mem::zeroed();
 ofn.size=std::mem::size_of::<OpenFileName>() as u32;
 ofn.owner=owner;
 ofn.filter=filter.as_ptr();
 ofn.file=buf.as_mut_ptr();
 ofn.max_file=buf.len() as u32;
 ofn.filter_index=1;
 ofn.title=title.as_ptr();
 ofn.flags=0x00081804; // EXPLORER | FILEMUSTEXIST | PATHMUSTEXIST | HIDEREADONLY
 ofn.def_ext=ext.as_ptr();
 if GetOpenFileNameW(&mut ofn)==0 {return None}
 let len=buf.iter().position(|&c|c==0).unwrap_or(buf.len());
 Some(String::from_utf16_lossy(&buf[..len]))
}
unsafe fn sync_edits(a:&App) {
 for i in 0..4 {ShowWindow(a.paths[i],if a.config.actions[i]==1 {5} else {0});}
}
unsafe fn fill_round(dc:H,color:u32,r:Rect,radius:i32) {
 let b=CreateSolidBrush(color);
 let ob=SelectObject(dc,b);
 let op=SelectObject(dc,GetStockObject(8)); // NULL_PEN
 RoundRect(dc,r.left,r.top,r.right,r.bottom,radius,radius);
 SelectObject(dc,op); SelectObject(dc,ob); DeleteObject(b);
}
unsafe fn stroke_round(dc:H,color:u32,width:i32,r:Rect,radius:i32) {
 let p=CreatePen(0,width,color);
 let op=SelectObject(dc,p);
 let ob=SelectObject(dc,GetStockObject(5)); // NULL_BRUSH
 RoundRect(dc,r.left,r.top,r.right,r.bottom,radius,radius);
 SelectObject(dc,ob); SelectObject(dc,op); DeleteObject(p);
}
unsafe fn fill_ellipse(dc:H,color:u32,r:Rect) {
 let b=CreateSolidBrush(color);
 let ob=SelectObject(dc,b);
 let op=SelectObject(dc,GetStockObject(8));
 Ellipse(dc,r.left,r.top,r.right,r.bottom);
 SelectObject(dc,op); SelectObject(dc,ob); DeleteObject(b);
}
unsafe fn draw_text(dc:H,font:H,color:u32,s:&str,r:Rect,fmt:u32) {
 let of=SelectObject(dc,font);
 SetTextColor(dc,color); SetBkMode(dc,1);
 let mut rr=r; let t=wide(s);
 DrawTextW(dc,t.as_ptr(),(t.len()-1) as i32,&mut rr,fmt);
 SelectObject(dc,of);
}
unsafe fn build(h:H,a:&mut App) {
 for i in 0..4 {
  let r=edit_rect(i);
  a.paths[i]=CreateWindowExW(0,wide("EDIT").as_ptr(),wide(&a.config.paths[i]).as_ptr(),CHILD|0x0080,r.left,r.top,r.right-r.left,r.bottom-r.top,h,200+i as H,a.instance,null_mut());
  SendMessageW(a.paths[i],0x0030,a.font_text as usize,1); // WM_SETFONT
 }
 let d=dwell_rect();
 a.dwell=CreateWindowExW(0,wide("EDIT").as_ptr(),wide(&a.config.dwell.to_string()).as_ptr(),CHILD|0x2000,d.left,d.top,d.right-d.left,d.bottom-d.top,h,300,a.instance,null_mut());
 SendMessageW(a.dwell,0x0030,a.font_text as usize,1);
 sync_edits(a);
}
unsafe fn paint(a:&App,dc:H) {
 if a.bg_dc!=0 {BitBlt(dc,0,0,CW,CH,a.bg_dc,0,0,0x00CC0020);}
 // Neon frame, three strokes: glow, mid, core.
 stroke_round(dc,0x00522A0B,10,Rect {left:7,top:7,right:CW-7,bottom:CH-7},28);
 stroke_round(dc,0x00D96F1E,2,Rect {left:10,top:10,right:CW-10,bottom:CH-10},26);
 stroke_round(dc,0x00FFC45C,1,Rect {left:12,top:12,right:CW-12,bottom:CH-12},24);
 draw_text(dc,a.font_title,0x00F3EDE6,"CORNER PILOT",Rect {left:MX,top:22,right:MX+400,bottom:54},0x20);
 draw_text(dc,a.font_small,0x00998A7D,"Rest the pointer in a corner to trigger its action.",Rect {left:MX,top:58,right:MX+520,bottom:80},0x20);
 for i in 0..4 {
  let r=row_rect(i);
  fill_round(dc,0x00231A14,r,16);
  stroke_round(dc,0x0037291F,1,r,16);
  // Corner glyph: outlined square with a filled blue square in that corner.
  let g=Rect {left:r.left+20,top:r.top+20,right:r.left+64,bottom:r.top+64};
  stroke_round(dc,0x0046352B,2,g,10);
  let sq=14;
  let bx=if i%2==0 {g.left+5} else {g.right-5-sq};
  let by=if i<2 {g.top+5} else {g.bottom-5-sq};
  fill_round(dc,0x00FF9B3D,Rect {left:bx,top:by,right:bx+sq,bottom:by+sq},4);
  draw_text(dc,a.font_text,0x00F3EDE6,NAMES[i],Rect {left:r.left+80,top:r.top+10,right:r.left+460,bottom:r.top+32},0x20);
  draw_text(dc,a.font_small,0x00998A7D,ACTIONS[a.config.actions[i]],Rect {left:r.left+80,top:r.top+34,right:r.left+460,bottom:r.top+56},0x20);
  let d=dropdown_rect(i);
  fill_round(dc,0x0030221A,d,10);
  stroke_round(dc,0x0046362A,1,d,10);
  draw_text(dc,a.font_small,0x00F3EDE6,ACTIONS[a.config.actions[i]],Rect {left:d.left+12,top:d.top,right:d.right-26,bottom:d.bottom},0x24);
  draw_text(dc,a.font_small,0x00998A7D,"\u{25BE}",Rect {left:d.right-22,top:d.top,right:d.right-8,bottom:d.bottom},0x24);
  if a.config.actions[i]==1 {
   let b=browse_rect(i);
   fill_round(dc,0x0030221A,b,8);
   stroke_round(dc,0x0046362A,1,b,8);
   draw_text(dc,a.font_small,0x00F3EDE6,"Browse",b,0x25);
  }
 }
 draw_text(dc,a.font_text,0x00F3EDE6,"Hold time",Rect {left:MX,top:556,right:MX+92,bottom:582},0x24);
 draw_text(dc,a.font_small,0x00998A7D,"ms",Rect {left:MX+174,top:556,right:MX+200,bottom:582},0x24);
 draw_text(dc,a.font_small,0x00F3EDE6,"Run at Windows startup",Rect {left:MX+ROW_W-44-12-260,top:554,right:MX+ROW_W-56,bottom:578},0x26);
 let t=toggle_rect();
 fill_round(dc,if a.startup_on {0x00FF9B3D} else {0x0046362A},t,12);
 let knob=if a.startup_on {Rect {left:t.right-26,top:t.top+4,right:t.right-6,bottom:t.bottom-4}} else {Rect {left:t.left+6,top:t.top+4,right:t.left+26,bottom:t.bottom-4}};
 fill_ellipse(dc,0x00FFFFFF,knob);
 let s=save_rect();
 fill_round(dc,0x00FF9B3D,s,12);
 draw_text(dc,a.font_btn,0x00FFFFFF,"Save settings",s,0x25);
 draw_text(dc,a.font_small,0x00998A7D,&a.status_msg,Rect {left:MX,top:616,right:s.left-12,bottom:644},0x24);
 draw_text(dc,a.font_small,0x0086715E,"Built in Rust by Lorence Laudenio",Rect {left:MX,top:664,right:CW-MX,bottom:688},0x21);
}
unsafe fn render_bg(a:&mut App) {
 let px=a.bg_bits; if px.is_null() {return}
 // Dark base with a blue glow from the top-left corner.
 for y in 0..CH {
  for x in 0..CW {
   let d=((x*x+y*y) as f32).sqrt();
   let t=(1.0-d/780.0).max(0.0);
   let k=t*t*0.75;
   let r=(14.0+(61.0-14.0)*k) as u32;
   let g=(17.0+(155.0-17.0)*k) as u32;
   let b=(22.0+(255.0-22.0)*k) as u32;
   *px.add((y*CW+x) as usize)=(0xFF<<24)|(r<<16)|(g<<8)|b; // BGRA in memory: A<<24 | R<<16 | G<<8 | B
  }
 }
}
fn app_name(path:&str)->String {
 let p=path.trim();
 let stem=PathBuf::from(p).file_stem().map(|s|s.to_string_lossy().into_owned()).unwrap_or_else(||p.to_string());
 let mut chars=stem.chars();
 match chars.next() {Some(f)=>f.to_uppercase().chain(chars).collect(),None=>String::new()}
}
unsafe fn action(a:&mut App,h:H,kind:usize,path:&str) {
 match kind {
  1=>{if path.trim().is_empty() {set_status(a,"Enter an application path first.");return}
   toast(a,&format!("Opening {}",app_name(path)));
   match std::process::Command::new(path.trim()).spawn() {
    Ok(_)=>set_status(a,"Application launched."),
    Err(e)=>set_status(a,&format!("Could not launch: {e}"))
   }
  }
  2=>{
   match screenshot() {
   Ok(s)=>{a.shot_w=s.w;a.shot_h=s.h;a.shot_pixels=s.pixels;a.shot_path=s.path.to_string_lossy().into_owned();shutter(a);play_shutter(a);neon(a);preview_show(a);toast(a,"Took a screenshot");set_status(a,&format!("Saved {}",s.path.display()));},
   Err(e)=>{toast(a,"Screenshot failed");set_status(a,&format!("Screenshot failed: {e}"));MessageBeep(0x10);}
  }}
  3=>{
   toast(a,"Opening action menu");
   let p={let mut p=Point::default();GetCursorPos(&mut p);p};
   let menu=CreatePopupMenu();
   if menu==0 {return}
   AppendMenuW(menu,0,1,wide("Open Notepad").as_ptr());
   AppendMenuW(menu,0,2,wide("Screenshot desktop").as_ptr());
   AppendMenuW(menu,0,3,wide("Open settings").as_ptr());
   SetForegroundWindow(h);
   let choice=TrackPopupMenu(menu,0x0100|0x0080,p.x,p.y,0,h,null());
   DestroyMenu(menu);
   match choice {1=>action(a,h,1,"notepad.exe"),2=>action(a,h,2,""),3=>{ShowWindow(h,9);SetForegroundWindow(h);},_=>{}}
  }
  _=>{}
 }
}
const FLASH:i32=320;
unsafe fn render_flash(a:&mut App) {
 if !a.flash_active || a.flash==0 || a.flash_dc==0 || a.flash_bits.is_null() {return}
 let t=a.flash_start.elapsed().as_secs_f32()/0.45;
 if t>=1.0 {a.flash_active=false;KillTimer(a.flash,3);ShowWindow(a.flash,0);return}
 // Bump: quick pop with slight overshoot, then settle while fading.
 let scale=if t<0.25 {0.55+0.5*(t/0.25)} else {1.05-0.05*((t-0.25)/0.75)};
 let fade=(1.0-t)*(1.0-t);
 let r=FLASH as f32/2.0*scale; let r2=r*r; let gain=fade*255.0;
 let px=a.flash_bits;
 for y in 0..FLASH {
  for x in 0..FLASH {
   let dx=(x-FLASH/2) as f32; let dy=(y-FLASH/2) as f32;
   let d2=dx*dx+dy*dy;
   let al=if d2>=r2 {0} else {let k=1.0-(d2/r2).sqrt();(gain*k*k) as u32};
   // Premultiplied BGRA for a blue glow (COLORREF 0x00D77800): R=0, G=120, B=215.
   *px.add((y*FLASH+x) as usize)=(al<<24)|(((120*al)/255)<<8)|((215*al)/255);
  }
 }
 let mut dst=Point {x:-FLASH/2,y:-FLASH/2};
 let w=GetSystemMetrics(0); let ht=GetSystemMetrics(1);
 if a.flash_corner%2==1 {dst.x=w-FLASH/2}
 if a.flash_corner>=2 {dst.y=ht-FLASH/2}
 let src=Point::default();
 let size=Sz {cx:FLASH,cy:FLASH};
 let blend=Blend {op:0,flags:0,alpha:255,format:1};
 let screen=GetDC(0);
 UpdateLayeredWindow(a.flash,screen,&dst,&size,a.flash_dc,&src,0,&blend,2);
 ReleaseDC(0,screen);
}
unsafe fn flash(a:&mut App,i:usize) {
 if a.flash==0 {return}
 a.flash_corner=i; a.flash_start=Instant::now(); a.flash_active=true;
 render_flash(a);
 ShowWindow(a.flash,4);
 SetTimer(a.flash,3,16,None);
}
const TOAST_W:i32=720;
const TOAST_H:i32=120;
const PREVIEW_W:i32=280;
const PREVIEW_H:i32=240;
unsafe fn toast(a:&App,text:&str) {
 if a.toast==0 {return}
 SetWindowTextW(a.toast,wide(text).as_ptr());
 let w=GetSystemMetrics(0); let ht=GetSystemMetrics(1);
 // Raise above other topmost windows before showing.
 SetWindowPos(a.toast,-1,0,0,0,0,0x0001|0x0002|0x0010);
 SetWindowPos(a.toast,-1,(w-TOAST_W)/2,(ht-TOAST_H)/2,TOAST_W,TOAST_H,0x0010|0x0040);
 InvalidateRect(a.toast,null(),1);
 SetTimer(a.toast,4,1200,None);
}
unsafe fn preview_show(a:&App) {
 if a.preview==0 {return}
 let ht=GetSystemMetrics(1);
 SetWindowPos(a.preview,-1,16,ht-PREVIEW_H-16,PREVIEW_W,PREVIEW_H,0x0010|0x0040);
 InvalidateRect(a.preview,null(),1);
 SetTimer(a.preview,5,15000,None);
}
const SHUTTER_SECS:f32=0.22;
const SHUTTER_ALPHA:u8=90;
// Two short noise clicks with fast decay, close to a camera shutter.
fn shutter_wav()->Vec<u8> {
 const RATE:u32=22050;
 let len=RATE*12/100;
 let mut seed=0x12345678u32;
 let mut noise=move||{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;(seed as f32/4294967295.0)*2.0-1.0};
 let mut samples=Vec::with_capacity(len as usize*2);
 for i in 0..len {
  let t=i as f32/RATE as f32;
  let mut v=0.0;
  for (start,amp) in [(0.0f32,0.8f32),(0.055,0.5)] {
   let dt=t-start;
   if dt>=0.0 {v+=amp*(-dt/0.008).exp()*noise();}
  }
  let s=(v.clamp(-1.0,1.0)*32767.0) as i16;
  samples.extend_from_slice(&s.to_le_bytes());
 }
 let data=samples.len() as u32;
 let mut w=Vec::with_capacity(44+samples.len());
 w.extend_from_slice(b"RIFF"); w.extend_from_slice(&(36+data).to_le_bytes()); w.extend_from_slice(b"WAVE");
 w.extend_from_slice(b"fmt "); w.extend_from_slice(&16u32.to_le_bytes());
 w.extend_from_slice(&1u16.to_le_bytes()); w.extend_from_slice(&1u16.to_le_bytes());
 w.extend_from_slice(&RATE.to_le_bytes()); w.extend_from_slice(&(RATE*2).to_le_bytes());
 w.extend_from_slice(&2u16.to_le_bytes()); w.extend_from_slice(&16u16.to_le_bytes());
 w.extend_from_slice(b"data"); w.extend_from_slice(&data.to_le_bytes()); w.extend_from_slice(&samples);
 w
}
unsafe fn play_shutter(a:&App) {
 if a.shutter_wav.is_empty() {return}
 PlaySoundW(a.shutter_wav.as_ptr() as *const W,0,0x1|0x2|0x4); // ASYNC | NODEFAULT | MEMORY
}
unsafe fn shutter(a:&mut App) {
 if a.shutter==0 {return}
 let x=GetSystemMetrics(76); let y=GetSystemMetrics(77);
 let w=GetSystemMetrics(78); let h=GetSystemMetrics(79);
 SetWindowPos(a.shutter,-1,x,y,w,h,0x0010|0x0040);
 SetLayeredWindowAttributes(a.shutter,0,SHUTTER_ALPHA,2); // LWA_ALPHA
 a.shutter_start=Instant::now(); a.shutter_active=true;
 SetTimer(a.shutter,6,16,None);
}
unsafe fn shutter_tick(a:&mut App) {
 if !a.shutter_active {return}
 let t=a.shutter_start.elapsed().as_secs_f32()/SHUTTER_SECS;
 if t>=1.0 {a.shutter_active=false;KillTimer(a.shutter,6);ShowWindow(a.shutter,0);return}
 let alpha=((1.0-t)*(1.0-t)*SHUTTER_ALPHA as f32) as u8;
 SetLayeredWindowAttributes(a.shutter,0,alpha,2);
}
const NEON_SECS:f32=0.7;
// Glowing rectangle frame around the primary display, drawn once per size.
unsafe fn neon_render(a:&mut App,w:i32,h:i32) {
 if w<=0 || h<=0 {return}
 if w!=a.neon_w || h!=a.neon_h || a.neon_bits.is_null() {
  if a.neon_dc!=0 {DeleteDC(a.neon_dc);a.neon_dc=0}
  if a.neon_bmp!=0 {DeleteObject(a.neon_bmp);a.neon_bmp=0}
  a.neon_bits=null_mut(); a.neon_w=0; a.neon_h=0;
  let screen=GetDC(0);
  let dc=CreateCompatibleDC(screen);
  let mut bits:*mut c_void=null_mut();
  let info=Bmi {header:BmiHeader {size:40,width:w,height:h,planes:1,bits:32,compression:0,image_size:(w*h*4) as u32,x:0,y:0,used:0,important:0}, colors:[0]};
  let bmp=if dc!=0 {CreateDIBSection(screen,&info,0,&mut bits,0,0)} else {0};
  ReleaseDC(0,screen);
  if dc==0 || bmp==0 || bits.is_null() {if dc!=0 {DeleteDC(dc);} if bmp!=0 {DeleteObject(bmp);} return}
  SelectObject(dc,bmp);
  a.neon_dc=dc; a.neon_bmp=bmp; a.neon_bits=bits as *mut u32; a.neon_w=w; a.neon_h=h;
 }
 let px=a.neon_bits;
 let radius=30.0f32;
 for y in 0..h {
  for x in 0..w {
   let d=x.min(w-1-x).min(y).min(h-1-y) as f32;
   let al=if d>radius {0} else if d<1.5 {255} else {let k=1.0-d/radius;(k*k*255.0) as u32};
   // Premultiplied BGRA, neon blue: R=61, G=155, B=255.
   *px.add((y*w+x) as usize)=(al<<24)|(((61*al)/255)<<16)|(((155*al)/255)<<8)|((255*al)/255);
  }
 }
}
unsafe fn neon(a:&mut App) {
 if a.neon==0 {return}
 let w=GetSystemMetrics(0); let h=GetSystemMetrics(1);
 neon_render(a,w,h);
 if a.neon_w==0 {return}
 let dst=Point::default(); let src=Point::default();
 let size=Sz {cx:w,cy:h};
 let blend=Blend {op:0,flags:0,alpha:255,format:1};
 let screen=GetDC(0);
 UpdateLayeredWindow(a.neon,screen,&dst,&size,a.neon_dc,&src,0,&blend,2);
 ReleaseDC(0,screen);
 ShowWindow(a.neon,4);
 a.neon_start=Instant::now(); a.neon_active=true;
 SetTimer(a.neon,7,50,None);
}
unsafe fn neon_tick(a:&mut App) {
 if !a.neon_active {return}
 let t=a.neon_start.elapsed().as_secs_f32()/NEON_SECS;
 if t>=1.0 {a.neon_active=false;KillTimer(a.neon,7);ShowWindow(a.neon,0);return}
 let alpha=(std::f32::consts::PI*t).sin()*255.0;
 let dst=Point::default(); let src=Point::default();
 let size=Sz {cx:a.neon_w,cy:a.neon_h};
 let blend=Blend {op:0,flags:0,alpha:alpha as u8,format:1};
 let screen=GetDC(0);
 UpdateLayeredWindow(a.neon,screen,&dst,&size,a.neon_dc,&src,0,&blend,2);
 ReleaseDC(0,screen);
}
unsafe fn tick(a:&mut App,h:H) {
 let mut p=Point::default(); if GetCursorPos(&mut p)==0 {return}
 // Four corners of the primary display, with a small activation zone.
 let w=GetSystemMetrics(0); let ht=GetSystemMetrics(1); let z=5;
 let corner=if p.x>=0 && p.x<z && p.y>=0 && p.y<z {Some(0)}
 else if p.x>=w-z && p.x<w && p.y>=0 && p.y<z {Some(1)}
 else if p.x>=0 && p.x<z && p.y>=ht-z && p.y<ht {Some(2)}
 else if p.x>=w-z && p.x<w && p.y>=ht-z && p.y<ht {Some(3)} else {None};
 if corner!=a.active {a.active=corner;a.entered=Instant::now();a.fired=false;}
 if let Some(i)=corner {
  if !a.fired && a.entered.elapsed()>=Duration::from_millis(a.config.dwell as u64) {
   a.fired=true;
   let kind=a.config.actions[i]; let path=a.config.paths[i].clone();
   // Screenshot first, effects after, so the feedback is not inside the capture.
   if kind==2 {action(a,h,kind,&path);flash(a,i);}
   else {if kind!=0 {flash(a,i);} action(a,h,kind,&path);}
  }
 }
}
unsafe fn save_ui(a:&mut App) {
 let mut c=a.config.clone();
 let dwell=edit_text(a.dwell).trim().parse::<u32>().ok();
 if let Some(d)=dwell {if !(100..=5000).contains(&d) {set_status(a,"Hold time must be between 100 and 5000 ms.");return} c.dwell=d;}
 else {set_status(a,"Enter a valid hold time in milliseconds.");return}
 for i in 0..4 {
  c.paths[i]=edit_text(a.paths[i]);
  if c.actions[i]==1 && c.paths[i].trim().is_empty() {set_status(a,&format!("Enter an application for {}.",NAMES[i]));return}
 }
 match save(&c) {
  Ok(())=>{a.config=c;a.active=None;a.fired=true;
   match set_startup(a.startup_on) {
    Ok(())=>set_status(a,"Settings saved. Corners are active."),
    Err(e)=>set_status(a,&format!("Settings saved, but the startup setting failed: {e}"))
   }
  },
  Err(e)=>set_status(a,&format!("Could not save settings: {e}"))
 }
}
unsafe fn corner_menu(a:&mut App,h:H,i:usize) {
 let p={let mut p=Point::default();GetCursorPos(&mut p);p};
 let menu=CreatePopupMenu();
 if menu==0 {return}
 for (n,s) in ACTIONS.iter().enumerate() {
  AppendMenuW(menu,if a.config.actions[i]==n {0x8} else {0},n+1,wide(s).as_ptr()); // MF_CHECKED
 }
 SetForegroundWindow(h);
 let choice=TrackPopupMenu(menu,0x0100|0x0080,p.x,p.y,0,h,null());
 DestroyMenu(menu);
 if choice>0 {
  a.config.actions[i]=choice as usize-1;
  sync_edits(a);
  InvalidateRect(h,null(),1);
 }
}
unsafe extern "system" fn wnd(h:H,m:u32,w:usize,l:isize)->isize {
 if APP.is_null() {return DefWindowProcW(h,m,w,l)}
 // Popup menus can dispatch messages recursively. Ignore timer ticks during menu interaction.
 match m {
  0x0001=>{(*APP).wnd=h;build(h,&mut *APP);SetTimer(h,1,50,None);0},
  0x000F=>{
   let mut ps:Paint=std::mem::zeroed();
   let dc=BeginPaint(h,&mut ps);
   paint(&*APP,dc);
   EndPaint(h,&ps); 0
  },
  0x0014=>1, // WM_ERASEBKGND: the paint handler covers the client area
  0x0133=>{ // WM_CTLCOLOREDIT
   let dc=w as H;
   SetTextColor(dc,0x00F3EDE6);
   SetBkColor(dc,0x00201810);
   (*APP).edit_brush
  },
  0x0201=>{ // WM_LBUTTONDOWN
   let x=(l & 0xffff) as i16 as i32; let y=((l>>16) & 0xffff) as i16 as i32;
   let a=&mut *APP;
   if inside(save_rect(),x,y) {save_ui(a);}
   else if inside(toggle_rect(),x,y) {a.startup_on=!a.startup_on;InvalidateRect(h,null(),1);}
   else {
    for i in 0..4 {
     if inside(dropdown_rect(i),x,y) {corner_menu(a,h,i);break}
     if a.config.actions[i]==1 && inside(browse_rect(i),x,y) {
      if let Some(p)=browse_exe(h) {SetWindowTextW(a.paths[i],wide(&p).as_ptr());}
      break
     }
    }
   }
   0
  },
  0x0113 if w==1=>{
   static mut BUSY:bool=false;
   if !BUSY {BUSY=true;tick(&mut *APP,h);BUSY=false;} 0
  },
  0x0010=>{KillTimer(h,1);DestroyWindow(h);0},
  0x0002=>{PostQuitMessage(0);0},
  _=>DefWindowProcW(h,m,w,l)
 }
}
unsafe extern "system" fn flash_wnd(h:H,m:u32,w:usize,l:isize)->isize {
 match m {
  0x0084=>-1, // WM_NCHITTEST: click-through
  0x0113 if w==3=>{if !APP.is_null() {render_flash(&mut *APP);} 0},
  _=>DefWindowProcW(h,m,w,l)
 }
}
unsafe extern "system" fn toast_wnd(h:H,m:u32,w:usize,l:isize)->isize {
 match m {
  0x0084=>-1, // WM_NCHITTEST: click-through
  0x0113 if w==4=>{KillTimer(h,4);ShowWindow(h,0);0},
  0x000F=>{
   let mut ps:Paint=std::mem::zeroed();
   let dc=BeginPaint(h,&mut ps);
   let mut buf=[0u16;128];
   let n=GetWindowTextW(h,buf.as_mut_ptr(),128);
   let font=SelectObject(dc,if APP.is_null() {GetStockObject(17)} else {(*APP).font}); // DEFAULT_GUI_FONT fallback
   SetBkMode(dc,1); // TRANSPARENT
   SetTextColor(dc,0x00FFFFFF);
   let mut r=ps.rect;
   DrawTextW(dc,buf.as_ptr(),n,&mut r,0x00000001|0x00000004|0x00000020|0x00008000); // CENTER | VCENTER | SINGLELINE | END_ELLIPSIS
   SelectObject(dc,font);
   EndPaint(h,&ps); 0
  },
  _=>DefWindowProcW(h,m,w,l)
 }
}
unsafe extern "system" fn preview_wnd(h:H,m:u32,w:usize,l:isize)->isize {
 match m {
  0x0201=>{ // WM_LBUTTONDOWN: open the file in the default picture viewer
   if !APP.is_null() {
    let a=&mut *APP;
    if !a.shot_path.is_empty() {ShellExecuteW(0,wide("open").as_ptr(),wide(&a.shot_path).as_ptr(),null(),null(),1);}
    ShowWindow(h,0); KillTimer(h,5);
   } 0
  },
  0x0111=>{ // WM_COMMAND from the Keep / Discard buttons
   if !APP.is_null() {
    let a=&mut *APP;
    match (w & 0xffff) as usize {
     600=>{ShowWindow(h,0);KillTimer(h,5);}
     601=>{
      if !a.shot_path.is_empty() {let _=fs::remove_file(&a.shot_path);a.shot_path.clear();}
      toast(a,"Screenshot discarded");
      ShowWindow(h,0);KillTimer(h,5);
     }
     _=>{}
    }
   } 0
  },
  0x0113 if w==5=>{KillTimer(h,5);ShowWindow(h,0);0},
  0x000F=>{
   let mut ps:Paint=std::mem::zeroed();
   let dc=BeginPaint(h,&mut ps);
   if !APP.is_null() {
    let a=&*APP;
    if a.shot_w>0 && a.shot_h>0 && !a.shot_pixels.is_empty() {
     let iw=(ps.rect.right-ps.rect.left-16).max(1);
     let ih=(ps.rect.bottom-ps.rect.top-52).max(1);
     let scale=((iw as f32)/(a.shot_w as f32)).min((ih as f32)/(a.shot_h as f32));
     let dw=((a.shot_w as f32*scale) as i32).max(1); let dh=((a.shot_h as f32*scale) as i32).max(1);
     let dx=(ps.rect.right-ps.rect.left-dw)/2; let dy=(ps.rect.bottom-ps.rect.top-dh)/2;
     let info=Bmi {header:BmiHeader {size:40,width:a.shot_w,height:-a.shot_h,planes:1,bits:32,compression:0,image_size:(a.shot_w*a.shot_h*4) as u32,x:0,y:0,used:0,important:0}, colors:[0]};
     StretchDIBits(dc,dx,dy,dw,dh,0,0,a.shot_w,a.shot_h,a.shot_pixels.as_ptr() as *const c_void,&info,0,0x00CC0020);
    }
   }
   EndPaint(h,&ps); 0
  },
  _=>DefWindowProcW(h,m,w,l)
 }
}
unsafe extern "system" fn shutter_wnd(h:H,m:u32,w:usize,l:isize)->isize {
 match m {
  0x0084=>-1, // WM_NCHITTEST: click-through
  0x0113 if w==6=>{if !APP.is_null() {shutter_tick(&mut *APP);} 0},
  _=>DefWindowProcW(h,m,w,l)
 }
}
unsafe extern "system" fn neon_wnd(h:H,m:u32,w:usize,l:isize)->isize {
 match m {
  0x0084=>-1, // WM_NCHITTEST: click-through
  0x0113 if w==7=>{if !APP.is_null() {neon_tick(&mut *APP);} 0},
  _=>DefWindowProcW(h,m,w,l)
 }
}
pub fn run() {
 unsafe {
 SetProcessDPIAware();
 let inst=GetModuleHandleW(null());
 let class=wide("CornerPilotWindow");
 let wc=WndClass {style:3,proc:Some(wnd),extra:0,wndextra:0,instance:inst,icon:LoadIconW(inst,1usize as *const W),cursor:LoadCursorW(0,32512usize as *const W),brush:0,menu:null(),name:class.as_ptr()};
 if RegisterClassW(&wc)==0 {return}
 let flash_class=wide("CornerPilotFlash");
 let wc2=WndClass {style:0,proc:Some(flash_wnd),extra:0,wndextra:0,instance:inst,icon:0,cursor:0,brush:0,menu:null(),name:flash_class.as_ptr()};
 if RegisterClassW(&wc2)==0 {return}
 let toast_class=wide("CornerPilotToast");
 let wc3=WndClass {style:0,proc:Some(toast_wnd),extra:0,wndextra:0,instance:inst,icon:0,cursor:0,brush:CreateSolidBrush(0x00202020),menu:null(),name:toast_class.as_ptr()};
 if RegisterClassW(&wc3)==0 {return}
 let preview_class=wide("CornerPilotPreview");
 let wc4=WndClass {style:0,proc:Some(preview_wnd),extra:0,wndextra:0,instance:inst,icon:0,cursor:0,brush:CreateSolidBrush(0x00202020),menu:null(),name:preview_class.as_ptr()};
 if RegisterClassW(&wc4)==0 {return}
 let shutter_class=wide("CornerPilotShutter");
 let wc5=WndClass {style:0,proc:Some(shutter_wnd),extra:0,wndextra:0,instance:inst,icon:0,cursor:0,brush:CreateSolidBrush(0x00FFFFFF),menu:null(),name:shutter_class.as_ptr()};
 if RegisterClassW(&wc5)==0 {return}
 let neon_class=wide("CornerPilotNeon");
 let wc6=WndClass {style:0,proc:Some(neon_wnd),extra:0,wndextra:0,instance:inst,icon:0,cursor:0,brush:0,menu:null(),name:neon_class.as_ptr()};
 if RegisterClassW(&wc6)==0 {return}
 let mut a=Box::new(App {config:load(),paths:[0;4],dwell:0,wnd:0,startup_on:startup_enabled(),status_msg:String::from("Ready. Settings apply after saving."),
  font_title:0,font_text:0,font_small:0,font_btn:0,edit_brush:0,bg_dc:0,bg_bits:null_mut(),
  flash:0,flash_dc:0,flash_bits:null_mut(),flash_start:Instant::now(),flash_active:false,flash_corner:0,
  toast:0,preview:0,shot_w:0,shot_h:0,shot_pixels:Vec::new(),shot_path:String::new(),font:0,
  shutter:0,shutter_start:Instant::now(),shutter_active:false,shutter_wav:shutter_wav(),
  neon:0,neon_dc:0,neon_bmp:0,neon_bits:null_mut(),neon_w:0,neon_h:0,neon_start:Instant::now(),neon_active:false,
  active:None,entered:Instant::now(),fired:false,instance:inst});
 APP=&mut *a;
 a.font_title=CreateFontW(-30,0,0,0,700,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
 a.font_text=CreateFontW(-16,0,0,0,400,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
 a.font_small=CreateFontW(-14,0,0,0,400,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
 a.font_btn=CreateFontW(-16,0,0,0,600,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
 a.font=CreateFontW(-36,0,0,0,600,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
 a.edit_brush=CreateSolidBrush(0x00201810);
 {
  let screen=GetDC(0);
  let bg_dc=CreateCompatibleDC(screen);
  let mut bits:*mut c_void=null_mut();
  let info=Bmi {header:BmiHeader {size:40,width:CW,height:-CH,planes:1,bits:32,compression:0,image_size:(CW*CH*4) as u32,x:0,y:0,used:0,important:0}, colors:[0]};
  let bg_bmp=CreateDIBSection(screen,&info,0,&mut bits,0,0);
  ReleaseDC(0,screen);
  if bg_dc!=0 && bg_bmp!=0 {SelectObject(bg_dc,bg_bmp);a.bg_dc=bg_dc;a.bg_bits=bits as *mut u32;render_bg(&mut *a);}
 }
 let style=0x00CA0000u32;
 let mut wr=Rect {left:0,top:0,right:CW,bottom:CH};
 AdjustWindowRect(&mut wr,style,0);
 let h=CreateWindowExW(0,class.as_ptr(),wide("Corner Pilot").as_ptr(),style,0x80000000u32 as i32,0x80000000u32 as i32,wr.right-wr.left,wr.bottom-wr.top,0,0,inst,null_mut());
 if h==0 {APP=null_mut();return}
 let dark:i32=1;
 if DwmSetWindowAttribute(h,20,&dark as *const i32 as *const c_void,4)!=0 {DwmSetWindowAttribute(h,19,&dark as *const i32 as *const c_void,4);}
 a.flash=CreateWindowExW(0x080800A8,flash_class.as_ptr(),wide("").as_ptr(),0x80000000,0,0,FLASH,FLASH,0,0,inst,null_mut());
 a.toast=CreateWindowExW(0x08080088,toast_class.as_ptr(),wide("").as_ptr(),0x80000000,0,0,TOAST_W,TOAST_H,0,0,inst,null_mut());
 a.preview=CreateWindowExW(0x08000088,preview_class.as_ptr(),wide("").as_ptr(),0x80000000,0,0,PREVIEW_W,PREVIEW_H,0,0,inst,null_mut());
 control(a.preview,inst,"BUTTON","Keep",0,16,PREVIEW_H-36,118,28,600);
 control(a.preview,inst,"BUTTON","Discard",0,146,PREVIEW_H-36,118,28,601);
 a.shutter=CreateWindowExW(0x080800A8,shutter_class.as_ptr(),wide("").as_ptr(),0x80000000,0,0,0,0,0,0,inst,null_mut());
 a.neon=CreateWindowExW(0x080800A8,neon_class.as_ptr(),wide("").as_ptr(),0x80000000,0,0,0,0,0,0,inst,null_mut());
 let screen=GetDC(0);
 let flash_dc=CreateCompatibleDC(screen);
 let mut bits:*mut c_void=null_mut();
 let info=Bmi {header:BmiHeader {size:40,width:FLASH,height:FLASH,planes:1,bits:32,compression:0,image_size:(FLASH*FLASH*4) as u32,x:0,y:0,used:0,important:0}, colors:[0]};
 let flash_bmp=CreateDIBSection(screen,&info,0,&mut bits,0,0);
 ReleaseDC(0,screen);
 if flash_dc!=0 && flash_bmp!=0 {SelectObject(flash_dc,flash_bmp);}
 a.flash_dc=flash_dc; a.flash_bits=bits as *mut u32;
 ShowWindow(h,1);UpdateWindow(h);
 let mut msg:Msg=std::mem::zeroed();
 while GetMessageW(&mut msg,0,0,0)>0 {TranslateMessage(&msg);DispatchMessageW(&msg);}
 APP=null_mut();
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 #[test]
 fn checksums_match_known_vectors() {
  assert_eq!(crc32(&[b"123456789"]),0xCBF43926);
  assert_eq!(adler32(b"Wikipedia"),0x11E60398);
 }
 #[test]
 fn shutter_wav_is_valid() {
  let w=shutter_wav();
  assert_eq!(&w[..4],b"RIFF");
  assert_eq!(&w[8..12],b"WAVE");
  assert_eq!((w.len()-44) as u32,u32::from_le_bytes([w[40],w[41],w[42],w[43]]));
 }
 #[test]
 fn png_has_signature_and_chunks() {
  let p=png_bytes(2,2,&[0u8;16]);
  assert_eq!(&p[..8],[0x89,b'P',b'N',b'G',0x0D,0x0A,0x1A,0x0A]);
  assert_eq!(&p[12..16],b"IHDR");
  assert_eq!(&p[p.len()-8..p.len()-4],b"IEND");
 }
}
