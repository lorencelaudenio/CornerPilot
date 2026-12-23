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
#[repr(C)] #[derive(Default)]
struct TrackMouse { size:u32, flags:u32, hwnd:H, hover:u32 }
#[repr(C)]
struct BrowseInfo { owner:H, pidl:*mut c_void, display:*const W, title:*const W, flags:u32, callback:Option<unsafe extern "system" fn(H,u32,isize,isize)->i32>, data:isize, image:u32 }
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
#[repr(C)] #[derive(Clone, Copy)]
struct Guid { d1:u32, d2:u16, d3:u16, d4:[u8;8] }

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
 fn GetWindowRect(h:H,r:*mut Rect)->i32;
 fn GetForegroundWindow()->H;
 fn BeginPaint(h:H,ps:*mut Paint)->H; fn EndPaint(h:H,ps:*const Paint)->i32;
 fn DrawTextW(dc:H,s:*const W,n:i32,r:*mut Rect,fmt:u32)->i32;
 fn SetTextColor(dc:H,color:u32)->u32;
 fn UpdateLayeredWindow(h:H,dst:H,pt:*const Point,size:*const Sz,src:H,srcpt:*const Point,key:u32,blend:*const Blend,flags:u32)->i32;
 fn SetLayeredWindowAttributes(h:H,key:u32,alpha:u8,flags:u32)->i32;
 fn SetProcessDPIAware()->i32;
 fn TrackMouseEvent(t:*mut TrackMouse)->i32;
 fn SetCursor(c:H)->H;
 fn FindWindowW(class:*const W,name:*const W)->H;
 fn PostMessageW(h:H,msg:u32,w:usize,l:isize)->i32;
 fn LockWorkStation()->i32;
 fn keybd_event(bvk:u8,bscan:u8,flags:u32,extra:usize);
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
 fn GetDeviceCaps(dc:H,index:i32)->i32;
}
#[link(name="kernel32")] extern "system" {
 fn GetModuleHandleW(name:*const W)->H;
 fn CreateMutexW(attr:*const c_void,owner:i32,name:*const W)->H;
 fn OpenMutexW(access:u32,inherit:i32,name:*const W)->H;
}
#[link(name="shell32")] extern "system" {
 fn ShellExecuteW(h:H,op:*const W,file:*const W,params:*const W,dir:*const W,show:i32)->H;
 fn SHBrowseForFolderW(info:*mut BrowseInfo)->*mut c_void;
 fn SHGetPathFromIDListW(pidl:*const c_void,path:*mut W)->i32;
}
#[link(name="ole32")] extern "system" {
 fn CoInitializeEx(pv:*mut c_void,flags:u32)->i32;
 fn CoCreateInstance(rclsid:*const Guid,outer:*mut c_void,ctx:u32,riid:*const Guid,out:*mut *mut c_void)->i32;
 fn CoTaskMemFree(p:*mut c_void);
}
#[link(name="winmm")] extern "system" { fn PlaySoundW(sound:*const W,module:H,flags:u32)->i32; }
#[link(name="comdlg32")] extern "system" { fn GetOpenFileNameW(ofn:*mut OpenFileName)->i32; }
#[link(name="advapi32")] extern "system" {
 fn RegOpenKeyExW(key:H,sub:*const W,opt:u32,access:u32,out:*mut H)->i32;
 fn RegQueryValueExW(key:H,name:*const W,reserved:*mut u32,kind:*mut u32,data:*mut u8,len:*mut u32)->i32;
 fn RegDeleteValueW(key:H,name:*const W)->i32;
 fn RegCloseKey(key:H)->i32;
}
#[link(name="dwmapi")] extern "system" { fn DwmSetWindowAttribute(h:H,attr:u32,value:*const c_void,size:u32)->i32; fn DwmGetWindowAttribute(h:H,attr:u32,value:*mut c_void,size:u32)->i32; }

fn wide(s:&str)->Vec<W> { s.encode_utf16().chain(Some(0)).collect() }
// Win32 COLORREF is 0x00BBGGRR, not the usual RGB hex order.
const fn rgb(r:u32,g:u32,b:u32)->u32 {r|(g<<8)|(b<<16)}
const CHILD:u32=0x40000000|0x10000000;
const NAMES:[&str;4]=["Top left","Top right","Bottom left","Bottom right"];

// Actions assigned to corners. Menu order matches MENU_ITEMS.
const ACT_LAUNCH:usize=0;
const ACT_SHOT_DESKTOP:usize=1;
const ACT_SHOT_WINDOW:usize=2;
const ACT_MENU:usize=3;
const ACT_OPEN_FILE:usize=4;
const ACT_OPEN_FOLDER:usize=5;
const ACT_LOCK:usize=6;
const ACT_SHOW_DESKTOP:usize=7;
const ACT_NONE:usize=usize::MAX;
const MENU_ITEMS:[&str;9]=["Launch Application","Screenshot Desktop","Screenshot Active Window","Show Action Menu","Open File","Open Folder","Lock Workstation","Show Desktop","Browse..."];

#[derive(Clone)]
struct Config { actions:[usize;4], paths:[String;4], dwell:u32 }
impl Default for Config {
 fn default()->Self { Self { actions:[ACT_LAUNCH,ACT_NONE,ACT_SHOT_DESKTOP,ACT_MENU], paths:["notepad.exe".into(),String::new(),String::new(),String::new()], dwell:500 } }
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
fn legacy_action(n:usize)->usize {
 // Old actions: 0 Disabled, 1 Launch, 2 Screenshot desktop, 3 Action menu.
 match n {1=>ACT_LAUNCH,2=>ACT_SHOT_DESKTOP,3=>ACT_MENU,_=>ACT_NONE}
}
fn load()->Config {
 let mut c=Config::default();
 if let Ok(s)=fs::read_to_string(base().join("settings.txt")) {
  let v:Vec<&str>=s.lines().collect();
  if v.first()==Some(&"v2") && v.len()==10 {
   c.dwell=v[1].parse::<u32>().unwrap_or(500).clamp(100,5000);
   for i in 0..4 {
    let n=v[2+i*2].parse::<usize>().unwrap_or(ACT_NONE);
    c.actions[i]=if n<MENU_ITEMS.len()-1 {n} else {ACT_NONE};
    c.paths[i]=unhex(v[3+i*2]).unwrap_or_default();
   }
  } else if v.len()==9 {
   // Legacy format: dwell, then action and hex path per corner. Old action 0 was Disabled.
   c.dwell=v[0].parse::<u32>().unwrap_or(500).clamp(100,5000);
   for i in 0..4 {
    c.actions[i]=legacy_action(v[1+i*2].parse::<usize>().unwrap_or(0));
    c.paths[i]=unhex(v[2+i*2]).unwrap_or_default();
   }
  }
 } c
}
fn save(c:&Config)->std::io::Result<()> {
 let mut s=String::from("v2\n");
 s.push_str(&format!("{}\n",c.dwell));
 for i in 0..4 {
  let n=if c.actions[i]==ACT_NONE {255} else {c.actions[i]};
  s.push_str(&format!("{}\n{}\n",n,hex(&c.paths[i])));
 }
 fs::write(base().join("settings.txt"),s)
}

// Startup is a .lnk in the per-user Startup folder, never the registry.
fn startup_lnk()->PathBuf {
 let dir=std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(base)
  .join("Microsoft").join("Windows").join("Start Menu").join("Programs").join("Startup");
 dir.join("CornerPilot.lnk")
}
fn startup_enabled()->bool { startup_lnk().exists() }
unsafe fn set_startup(on:bool)->Result<(),String> {
 let lnk=startup_lnk();
 if on {
  if let Some(parent)=lnk.parent() { fs::create_dir_all(parent).map_err(|e|e.to_string())?; }
  unsafe {create_shortcut(&lnk)}
 } else {
  match fs::remove_file(&lnk) {
   Ok(())=>Ok(()),
   Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(()),
   Err(e)=>Err(e.to_string())
  }
 }
}
const CLSID_SHELLLINK:Guid=Guid{d1:0x00021401,d2:0,d3:0,d4:[0xC0,0,0,0,0,0,0,0x46]};
const IID_ISHELLLINKW:Guid=Guid{d1:0x000214F9,d2:0,d3:0,d4:[0xC0,0,0,0,0,0,0,0x46]};
const IID_IPERSISTFILE:Guid=Guid{d1:0x0000010B,d2:0,d3:0,d4:[0xC0,0,0,0,0,0,0,0x46]};
type Com=*mut *mut c_void;
unsafe fn com_slot(obj:Com, idx:usize)->*mut c_void {*(*obj).cast::<*mut c_void>().add(idx)}
unsafe fn com_release(obj:Com) {
 let f:unsafe extern "system" fn(*mut c_void)->u32=std::mem::transmute(com_slot(obj,2));
 f(obj as *mut c_void);
}
unsafe fn create_shortcut(lnk:&PathBuf)->Result<(),String> {
 let mut link:*mut c_void=null_mut();
 let hr=CoCreateInstance(&CLSID_SHELLLINK,null_mut(),1,&IID_ISHELLLINKW,&mut link);
 if hr!=0 || link.is_null() {return Err(format!("cannot create shortcut object (0x{hr:08X})"))}
 let obj=link as Com;
 let exe=std::env::current_exe().map_err(|e|e.to_string())?;
 let exe_w=wide(&exe.to_string_lossy());
 let set_path:unsafe extern "system" fn(*mut c_void,*const W)->i32=std::mem::transmute(com_slot(obj,20));
 set_path(link,exe_w.as_ptr());
 let args=wide("--startup");
 let set_args:unsafe extern "system" fn(*mut c_void,*const W)->i32=std::mem::transmute(com_slot(obj,11));
 set_args(link,args.as_ptr());
 let dir=wide(&exe.parent().map(|p|p.to_string_lossy().into_owned()).unwrap_or_default());
 let set_dir:unsafe extern "system" fn(*mut c_void,*const W)->i32=std::mem::transmute(com_slot(obj,9));
 set_dir(link,dir.as_ptr());
 let desc=wide("Corner Pilot hot corners");
 let set_desc:unsafe extern "system" fn(*mut c_void,*const W)->i32=std::mem::transmute(com_slot(obj,7));
 set_desc(link,desc.as_ptr());
 let set_icon:unsafe extern "system" fn(*mut c_void,*const W,i32)->i32=std::mem::transmute(com_slot(obj,17));
 set_icon(link,exe_w.as_ptr(),0);
 let mut persist:*mut c_void=null_mut();
 let qi:unsafe extern "system" fn(*mut c_void,*const Guid,*mut *mut c_void)->i32=std::mem::transmute(com_slot(obj,0));
 let hr=qi(link,&IID_IPERSISTFILE,&mut persist);
 if hr!=0 || persist.is_null() {com_release(obj); return Err(format!("cannot access shortcut file interface (0x{hr:08X})"))}
 let pobj=persist as Com;
 let persist_save:unsafe extern "system" fn(*mut c_void,*const W,i32)->i32=std::mem::transmute(com_slot(pobj,6));
 let lnk_w=wide(&lnk.to_string_lossy());
 let hr=persist_save(persist,lnk_w.as_ptr(),1);
 com_release(pobj);
 com_release(obj);
 if hr!=0 {Err(format!("cannot write startup shortcut (0x{hr:08X})"))} else {Ok(())}
}
const HKCU:H=0x80000001u32 as i32 as isize;
const RUN_KEY:&str="Software\\Microsoft\\Windows\\CurrentVersion\\Run";
// Older versions used a Run entry. Move it to the Startup folder shortcut, then remove it.
unsafe fn migrate_legacy_startup() {
 let mut key:H=0;
 if RegOpenKeyExW(HKCU,wide(RUN_KEY).as_ptr(),0,0x0003,&mut key)!=0 {return}
 let name=wide("CornerPilot");
 let mut len:u32=0;
 let exists=RegQueryValueExW(key,name.as_ptr(),null_mut(),null_mut(),null_mut(),&mut len)==0;
 if exists && set_startup(true).is_ok() {RegDeleteValueW(key,name.as_ptr());}
 RegCloseKey(key);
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
fn shot_dir()->PathBuf {
 std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("Pictures").join("CornerPilot")
}
fn save_shot(w:i32,h:i32,bgra:&[u8],prefix:&str)->Result<Shot,String> {
 let png=png_bytes(w,h,bgra);
 let root=shot_dir();
 fs::create_dir_all(&root).map_err(|e|e.to_string())?;
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis();
 let mut path=root.join(format!("{prefix}-{stamp}.png"));
 let mut n=0;
 let mut f=loop {match fs::OpenOptions::new().write(true).create_new(true).open(&path) {
  Ok(f)=>break f, Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>{n+=1;path=root.join(format!("{prefix}-{stamp}-{n}.png"));}, Err(e)=>return Err(e.to_string())
 }};
 f.write_all(&png).map_err(|e|e.to_string())?;
 Ok(Shot {path,w,h,pixels:bgra.to_vec()})
}
unsafe fn capture(x:i32,y:i32,w:i32,h:i32,prefix:&str)->Result<Shot,String> {
 if w<=0 || h<=0 {return Err("Invalid capture area".into())}
 let size=(w as usize).checked_mul(h as usize).and_then(|v|v.checked_mul(4)).ok_or("Area too large")?;
 if size>1_000_000_000 {return Err("Area too large".into())}
 let screen=GetDC(0);
 if screen==0 {return Err("Cannot access desktop".into())}
 let dc=CreateCompatibleDC(screen); let bmp=CreateCompatibleBitmap(screen,w,h);
 if dc==0 || bmp==0 {if dc!=0 {DeleteDC(dc);} if bmp!=0 {DeleteObject(bmp);} ReleaseDC(0,screen); return Err("Cannot allocate capture".into())}
 let old=SelectObject(dc,bmp);
 let ok=BitBlt(dc,0,0,w,h,screen,x,y,0x40CC0020);
 SelectObject(dc,old);
 let mut data=vec![0u8;size];
 let mut info=Bmi {header:BmiHeader {size:40,width:w,height:-h,planes:1,bits:32,compression:0,image_size:size as u32,x:0,y:0,used:0,important:0}, colors:[0]};
 let lines=if ok!=0 {GetDIBits(screen,bmp,0,h as u32,data.as_mut_ptr() as *mut c_void,&mut info,0)} else {0};
 DeleteObject(bmp); DeleteDC(dc); ReleaseDC(0,screen);
 if lines==0 {return Err("Capture failed".into())}
 save_shot(w,h,&data,prefix)
}
fn screenshot_desktop()->Result<Shot,String> {
 unsafe {
  let mut pt=Point::default(); GetCursorPos(&mut pt);
  let mon=MonitorFromPoint(pt,2); // nearest monitor to the pointer
  let mut mi=MonitorInfo {size:std::mem::size_of::<MonitorInfo>() as u32,..Default::default()};
  if mon==0 || GetMonitorInfoW(mon,&mut mi)==0 {return Err("Cannot find display".into())}
  let w=mi.rect.right-mi.rect.left; let h=mi.rect.bottom-mi.rect.top;
  capture(mi.rect.left,mi.rect.top,w,h,"Desktop")
 }
}
fn screenshot_window()->Result<Shot,String> {
 unsafe {
  let hwnd=GetForegroundWindow();
  if hwnd==0 {return Err("No active window".into())}
  let mut r=Rect::default();
  if GetWindowRect(hwnd,&mut r)==0 {return Err("Cannot read active window".into())}
  // Prefer the visible frame without the invisible resize borders.
  let mut frame=Rect::default();
  if DwmGetWindowAttribute(hwnd,9,&mut frame as *mut Rect as *mut c_void,std::mem::size_of::<Rect>() as u32)==0 {
   r=frame;
  }
  capture(r.left,r.top,r.right-r.left,r.bottom-r.top,"Window")
 }
}

// Layout is authored at 96 DPI and scaled to the display DPI.
static mut SCALE:f32=1.0;
fn sc(v:i32)->i32 { unsafe {(v as f32*SCALE).round() as i32} }
fn cw()->i32 {sc(CW)}
fn ch()->i32 {sc(CH)}
fn rect(l:i32,t:i32,r:i32,b:i32)->Rect {Rect {left:sc(l),top:sc(t),right:sc(r),bottom:sc(b)}}
const CW:i32=760;
const CH:i32=648;
const MX:i32=36;
const SCREEN_TOP:i32=84;
const SCREEN_H:i32=376;
const SCREEN_W:i32=CW-2*MX;
const ZONE_GAP:i32=16;
const ZONE_INSET:i32=22;
const ZONE_W:i32=(SCREEN_W-2*ZONE_INSET-ZONE_GAP)/2;
const ZONE_H:i32=(SCREEN_H-2*ZONE_INSET-ZONE_GAP)/2;
const MENU_W:i32=240;
const MENU_ITEM_H:i32=28;
const MENU_PAD:i32=8;
fn zone_design(i:usize)->(i32,i32,i32,i32) {
 let x0=MX+ZONE_INSET; let y0=SCREEN_TOP+ZONE_INSET;
 let x=if i%2==0 {x0} else {x0+ZONE_W+ZONE_GAP};
 let y=if i<2 {y0} else {y0+ZONE_H+ZONE_GAP};
 (x,y,x+ZONE_W,y+ZONE_H)
}
fn zone_rect(i:usize)->Rect { let (l,t,r,b)=zone_design(i); rect(l,t,r,b) }
fn panel_rect()->Rect {rect(MX,SCREEN_TOP,MX+SCREEN_W,SCREEN_TOP+SCREEN_H)}
fn menu_design(i:usize)->(i32,i32,i32,i32) {
 let (l,t,r,b)=zone_design(i);
 let h=MENU_PAD*2+MENU_ITEM_H*9;
 let x=if i%2==0 {l+8} else {r-8-MENU_W};
 let y=if i<2 {t+8} else {b-8-h};
 (x,y,x+MENU_W,y+h)
}
fn menu_rect(i:usize)->Rect { let (l,t,r,b)=menu_design(i); rect(l,t,r,b) }
fn menu_item_rect(i:usize,j:usize)->Rect {
 let m=menu_rect(i);
 let top=m.top+sc(MENU_PAD)+j as i32*sc(MENU_ITEM_H);
 Rect {left:m.left+sc(MENU_PAD),top,right:m.right-sc(MENU_PAD),bottom:top+sc(MENU_ITEM_H)}
}
fn dwell_rect()->Rect {rect(MX+96,480,MX+166,506)}
fn toggle_rect()->Rect {rect(CW-MX-46,482,CW-MX,506)}
fn save_rect()->Rect {rect(CW-MX-180,548,CW-MX,588)}
fn inside(r:Rect,x:i32,y:i32)->bool { x>=r.left && x<r.right && y>=r.top && y<r.bottom }
fn lerp(a:u32,b:u32,t:f32)->u32 {
 let t=t.clamp(0.0,1.0);
 let mix=|sh:u32|{let x=((a>>sh)&0xFF) as f32; let y=((b>>sh)&0xFF) as f32; ((x+(y-x)*t) as u32)&0xFF};
 (mix(16)<<16)|(mix(8)<<8)|mix(0)
}

struct App {
 config:Config, dwell:H, wnd:H, startup_on:bool, status_msg:String,
 font_title:H, font_text:H, font_small:H, font_btn:H, edit_brush:H,
 bg_dc:H, bg_bits:*mut u32,
 flash:H, flash_dc:H, flash_bits:*mut u32, flash_start:Instant, flash_active:bool, flash_corner:usize,
 toast:H, preview:H, shot_w:i32, shot_h:i32, shot_pixels:Vec<u8>, shot_path:String, font:H,
 shutter:H, shutter_start:Instant, shutter_active:bool, shutter_wav:Vec<u8>,
 neon:H, neon_dc:H, neon_bmp:H, neon_bits:*mut u32, neon_w:i32, neon_h:i32, neon_start:Instant, neon_active:bool,
 active:Option<usize>, entered:Instant, fired:bool, instance:H,
 hover:[f32;4], hover_target:Option<usize>, tracking:bool, menu:Option<usize>, menu_hover:Option<usize>, pulse:[f32;4]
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
unsafe fn pick_file_dialog(owner:H,filter:&str,title:&str,ext:&str)->Option<String> {
 let mut buf=[0u16;1024];
 let filter:Vec<W>=filter.encode_utf16().collect();
 let title=wide(title);
 let ext_w=wide(ext);
 let mut ofn:OpenFileName=std::mem::zeroed();
 ofn.size=std::mem::size_of::<OpenFileName>() as u32;
 ofn.owner=owner;
 ofn.filter=filter.as_ptr();
 ofn.file=buf.as_mut_ptr();
 ofn.max_file=buf.len() as u32;
 ofn.filter_index=1;
 ofn.title=title.as_ptr();
 ofn.flags=0x00081804; // EXPLORER | FILEMUSTEXIST | PATHMUSTEXIST | HIDEREADONLY
 ofn.def_ext=if ext.is_empty() {null()} else {ext_w.as_ptr()};
 if GetOpenFileNameW(&mut ofn)==0 {return None}
 let len=buf.iter().position(|&c|c==0).unwrap_or(buf.len());
 Some(String::from_utf16_lossy(&buf[..len]))
}
unsafe fn browse_exe(owner:H)->Option<String> {
 pick_file_dialog(owner,"Applications (*.exe)\0*.exe\0All files (*.*)\0*.*\0\0","Choose an application","exe")
}
unsafe fn pick_file(owner:H)->Option<String> {
 pick_file_dialog(owner,"All files (*.*)\0*.*\0\0","Choose a file","")
}
unsafe fn pick_folder(owner:H)->Option<String> {
 let mut buf=[0u16;1024];
 let title=wide("Choose a folder");
 let mut bi=BrowseInfo {owner,pidl:null_mut(),display:title.as_ptr(),title:title.as_ptr(),flags:0x51,callback:None,data:0,image:0}; // RETURNONLYFSDIRS | NEWDIALOGSTYLE | EDITBOX
 let pidl=SHBrowseForFolderW(&mut bi);
 if pidl.is_null() {return None}
 let ok=SHGetPathFromIDListW(pidl,buf.as_mut_ptr());
 CoTaskMemFree(pidl);
 if ok==0 {return None}
 let len=buf.iter().position(|&c|c==0).unwrap_or(buf.len());
 Some(String::from_utf16_lossy(&buf[..len]))
}
unsafe fn fill_round(dc:H,color:u32,r:Rect,radius:i32) {
 let b=CreateSolidBrush(color);
 let ob=SelectObject(dc,b);
 let op=SelectObject(dc,GetStockObject(8)); // NULL_PEN
 RoundRect(dc,r.left,r.top,r.right,r.bottom,radius,radius);
 SelectObject(dc,op); SelectObject(dc,ob); DeleteObject(b);
}
unsafe fn fill_rect(dc:H,color:u32,r:Rect) {
 let b=CreateSolidBrush(color);
 let ob=SelectObject(dc,b);
 let op=SelectObject(dc,GetStockObject(8));
 RoundRect(dc,r.left,r.top,r.right,r.bottom,0,0);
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
fn file_label(p:&str)->String {
 let name=PathBuf::from(p.trim()).file_name().map(|s|s.to_string_lossy().into_owned());
 match name {Some(n) if !n.is_empty()=>n, _=>p.trim().to_string()}
}
fn corner_label(a:&App,i:usize)->String {
 match a.config.actions[i] {
  ACT_NONE=>"Click to configure".into(),
  ACT_LAUNCH|ACT_OPEN_FILE|ACT_OPEN_FOLDER=>{
   let p=a.config.paths[i].trim();
   if p.is_empty() {MENU_ITEMS[a.config.actions[i]].into()} else {file_label(p)}
  }
  k if k<MENU_ITEMS.len()=>MENU_ITEMS[k].into(),
  _=>"Click to configure".into()
 }
}
unsafe fn build(h:H,a:&mut App) {
 let d=dwell_rect();
 a.dwell=CreateWindowExW(0,wide("EDIT").as_ptr(),wide(&a.config.dwell.to_string()).as_ptr(),CHILD|0x2000,d.left,d.top,d.right-d.left,d.bottom-d.top,h,300,a.instance,null_mut());
 SendMessageW(a.dwell,0x0030,a.font_text as usize,1); // WM_SETFONT
}
unsafe fn paint_zone(a:&App,dc:H,i:usize) {
 const ACCENT:u32=rgb(0x3B,0x82,0xF6);
 const PANEL:u32=rgb(0x0F,0x13,0x1C);
 let r=zone_rect(i);
 let hov=a.hover[i].clamp(0.0,1.0);
 let configured=a.config.actions[i]!=ACT_NONE;
 // Soft glow made of expanding rounded strokes.
 for k in (1..=4).rev() {
  let grow=sc(k*5);
  let inten=(hov*(1.0-k as f32/6.0)).max(0.0);
  if inten<0.02 {continue}
  let c=lerp(PANEL,ACCENT,inten*0.8);
  stroke_round(dc,c,sc(2),Rect {left:r.left-grow,top:r.top-grow,right:r.right+grow,bottom:r.bottom+grow},sc(18)+grow);
 }
 let fill=lerp(rgb(0x13,0x19,0x26),rgb(0x1B,0x30,0x48),hov*0.7);
 fill_round(dc,fill,r,sc(18));
 let border=lerp(if configured {rgb(0x2E,0x5A,0x96)} else {rgb(0x22,0x2B,0x3A)},ACCENT,hov);
 stroke_round(dc,border,sc(1),r,sc(18));
 if hov>0.05 {
  stroke_round(dc,lerp(rgb(0x13,0x19,0x26),ACCENT,hov*0.7),sc(1),Rect {left:r.left+sc(2),top:r.top+sc(2),right:r.right-sc(2),bottom:r.bottom-sc(2)},sc(16));
 }
 let p=a.pulse[i];
 if p>0.0 {
  let grow=sc(((1.0-p)*22.0) as i32);
  stroke_round(dc,lerp(PANEL,ACCENT,p*0.9),sc(2),Rect {left:r.left-grow,top:r.top-grow,right:r.right+grow,bottom:r.bottom+grow},sc(18)+grow);
 }
 // Corner glyph: outlined screen with a filled square in that corner.
 let g=Rect {left:r.left+sc(18),top:r.top+sc(18),right:r.left+sc(52),bottom:r.top+sc(52)};
 stroke_round(dc,lerp(rgb(0x30,0x3A,0x4C),ACCENT,hov*0.6),sc(1),g,sc(9));
 let sq=sc(12);
 let bx=if i%2==0 {g.left+sc(5)} else {g.right-sc(5)-sq};
 let by=if i<2 {g.top+sc(5)} else {g.bottom-sc(5)-sq};
 fill_round(dc,if configured {ACCENT} else {rgb(0x32,0x3C,0x4E)},Rect {left:bx,top:by,right:bx+sq,bottom:by+sq},sc(3));
 draw_text(dc,a.font_small,rgb(0x9A,0xA5,0xB8),NAMES[i],Rect {left:r.left+sc(62),top:r.top+sc(18),right:r.right-sc(30),bottom:r.top+sc(40)},0x24);
 if configured {fill_ellipse(dc,ACCENT,Rect {left:r.right-sc(22),top:r.top+sc(22),right:r.right-sc(14),bottom:r.top+sc(30)});}
 let label=corner_label(a,i);
 draw_text(dc,a.font_text,if configured {rgb(0xE8,0xEC,0xF4)} else {rgb(0x5B,0x64,0x78)},&label,Rect {left:r.left+sc(18),top:r.top+sc(76),right:r.right-sc(18),bottom:r.top+sc(108)},0x24|0x8000);
}
unsafe fn paint_menu(a:&App,dc:H,i:usize) {
 const ACCENT:u32=rgb(0x3B,0x82,0xF6);
 let m=menu_rect(i);
 fill_round(dc,rgb(0x08,0x0B,0x12),Rect {left:m.left+sc(4),top:m.top+sc(6),right:m.right+sc(4),bottom:m.bottom+sc(6)},sc(14));
 fill_round(dc,rgb(0x14,0x1C,0x2C),m,sc(14));
 stroke_round(dc,rgb(0x30,0x5C,0x96),sc(1),m,sc(14));
 for j in 0..MENU_ITEMS.len() {
  let ir=menu_item_rect(i,j);
  if j==8 {fill_rect(dc,rgb(0x22,0x30,0x46),Rect {left:ir.left,top:ir.top-sc(4),right:ir.right,bottom:ir.top-sc(3)});}
  if Some(j)==a.menu_hover {fill_round(dc,rgb(0x1E,0x3A,0x5E),ir,sc(8));}
  let color=if Some(j)==a.menu_hover {rgb(0xE8,0xEC,0xF4)} else if j==8 {rgb(0x6F,0xA8,0xFF)} else {rgb(0xAE,0xB8,0xC9)};
  draw_text(dc,a.font_small,color,MENU_ITEMS[j],Rect {left:ir.left+sc(12),top:ir.top,right:ir.right-sc(24),bottom:ir.bottom},0x24);
  if a.config.actions[i]==j {
   fill_ellipse(dc,ACCENT,Rect {left:ir.right-sc(14),top:(ir.top+ir.bottom)/2-sc(3),right:ir.right-sc(8),bottom:(ir.top+ir.bottom)/2+sc(3)});
  }
 }
}
unsafe fn paint(a:&App,dc:H) {
 if a.bg_dc!=0 {BitBlt(dc,0,0,cw(),ch(),a.bg_dc,0,0,0x00CC0020);}
 draw_text(dc,a.font_title,rgb(0xE8,0xEC,0xF4),"CORNER PILOT",rect(MX,18,MX+400,50),0x20);
 draw_text(dc,a.font_small,rgb(0x9A,0xA5,0xB8),"Click a corner to assign its action. Hover to preview.",rect(MX,52,CW-MX,74),0x20);
 let panel=panel_rect();
 fill_round(dc,rgb(0x0E,0x11,0x18),panel,sc(22));
 stroke_round(dc,rgb(0x1F,0x29,0x38),sc(1),panel,sc(22));
 for i in 0..4 {paint_zone(a,dc,i);}
 // Secondary settings.
 draw_text(dc,a.font_text,rgb(0xE8,0xEC,0xF4),"Hold time",rect(MX,480,MX+92,506),0x24);
 draw_text(dc,a.font_small,rgb(0x9A,0xA5,0xB8),"ms",rect(MX+172,480,MX+200,506),0x24);
 draw_text(dc,a.font_small,rgb(0xE8,0xEC,0xF4),"Run at Windows startup",rect(CW-MX-46-12-260,480,CW-MX-46-12,506),0x26);
 let t=toggle_rect();
 fill_round(dc,if a.startup_on {rgb(0x3B,0x82,0xF6)} else {rgb(0x30,0x3A,0x4C)},t,sc(12));
 let knob=if a.startup_on {Rect {left:t.right-sc(26),top:t.top+sc(4),right:t.right-sc(6),bottom:t.bottom-sc(4)}} else {Rect {left:t.left+sc(6),top:t.top+sc(4),right:t.left+sc(26),bottom:t.bottom-sc(4)}};
 fill_ellipse(dc,0x00FFFFFF,knob);
 let s=save_rect();
 fill_round(dc,rgb(0x3B,0x82,0xF6),s,sc(12));
 draw_text(dc,a.font_btn,0x00FFFFFF,"Save settings",s,0x25);
 draw_text(dc,a.font_small,rgb(0x9A,0xA5,0xB8),&a.status_msg,rect(MX,550,s.left-sc(16),586),0x24|0x8000);
 draw_text(dc,a.font_small,rgb(0x66,0x70,0x84),"Built in Rust by Lorence Laudenio",rect(MX,608,CW-MX,630),0x21);
 for i in 0..4 {if a.menu==Some(i) {paint_menu(a,dc,i);}}
}
unsafe fn render_bg(a:&mut App) {
 let px=a.bg_bits; if px.is_null() {return}
 let (w,h)=(cw(),ch());
 // Dark base with a blue glow from the top-left corner.
 for y in 0..h {
  for x in 0..w {
   let d=((x*x+y*y) as f32).sqrt();
   let t=(1.0-d/(w as f32*1.05)).max(0.0);
   let k=t*t*0.6;
   let r=(10.0+(32.0-10.0)*k) as u32;
   let g=(13.0+(74.0-13.0)*k) as u32;
   let b=(20.0+(150.0-20.0)*k) as u32;
   *px.add((y*w+x) as usize)=(0xFF<<24)|(r<<16)|(g<<8)|b; // BGRA in memory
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
  ACT_LAUNCH=>{
   let p=path.trim();
   if p.is_empty() {toast(a,"No application set");set_status(a,"Choose an application for this corner first.");return}
   match std::process::Command::new(p).spawn() {
    Ok(_)=>{toast(a,&format!("Opening {}",app_name(p)));set_status(a,"Application launched.");},
    Err(e)=>{toast(a,&format!("Cannot open {}",app_name(p)));set_status(a,&format!("Could not launch {p}: {e}"));MessageBeep(0x10);}
   }
  }
  ACT_SHOT_DESKTOP=>{
   match screenshot_desktop() {
    Ok(s)=>{a.shot_w=s.w;a.shot_h=s.h;a.shot_pixels=s.pixels;a.shot_path=s.path.to_string_lossy().into_owned();shutter(a);play_shutter(a);neon(a);preview_show(a);toast(a,"Took a screenshot");set_status(a,&format!("Saved {}",s.path.display()));},
    Err(e)=>{toast(a,"Screenshot failed");set_status(a,&format!("Screenshot failed: {e}"));MessageBeep(0x10);}
   }
  }
  ACT_SHOT_WINDOW=>{
   match screenshot_window() {
    Ok(s)=>{a.shot_w=s.w;a.shot_h=s.h;a.shot_pixels=s.pixels;a.shot_path=s.path.to_string_lossy().into_owned();shutter(a);play_shutter(a);neon(a);preview_show(a);toast(a,"Captured the active window");set_status(a,&format!("Saved {}",s.path.display()));},
    Err(e)=>{toast(a,"Window capture failed");set_status(a,&format!("Window capture failed: {e}"));MessageBeep(0x10);}
   }
  }
  ACT_MENU=>{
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
   match choice {1=>action(a,h,ACT_LAUNCH,"notepad.exe"),2=>action(a,h,ACT_SHOT_DESKTOP,""),3=>show_window(h),_=>{}}
  }
  ACT_OPEN_FILE=>{
   let p=path.trim();
   if p.is_empty() {toast(a,"No file set");return}
   let rc=ShellExecuteW(0,wide("open").as_ptr(),wide(p).as_ptr(),null(),null(),1);
   if rc <= 32 {toast(a,"Cannot open file");set_status(a,&format!("Could not open {p}"));MessageBeep(0x10);}
   else {toast(a,&format!("Opening {}",file_label(p)));}
  }
  ACT_OPEN_FOLDER=>{
   let p=path.trim();
   if p.is_empty() {toast(a,"No folder set");return}
   let rc=ShellExecuteW(0,wide("explore").as_ptr(),wide(p).as_ptr(),null(),null(),1);
   if rc <= 32 {toast(a,"Cannot open folder");set_status(a,&format!("Could not open {p}"));MessageBeep(0x10);}
   else {toast(a,&format!("Opening {}",file_label(p)));}
  }
  ACT_LOCK=>{toast(a,"Locking workstation");LockWorkStation();}
  ACT_SHOW_DESKTOP=>{toast(a,"Showing desktop");keybd_event(0x5B,0,0,0);keybd_event(0x44,0,0,0);keybd_event(0x44,0,2,0);keybd_event(0x5B,0,2,0);}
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
   // Premultiplied BGRA for a blue glow: R=59, G=130, B=246.
   *px.add((y*FLASH+x) as usize)=(al<<24)|(((130*al)/255)<<8)|((246*al)/255);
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
   // Premultiplied BGRA, electric blue: R=59, G=130, B=246.
   *px.add((y*w+x) as usize)=(al<<24)|(((59*al)/255)<<16)|(((130*al)/255)<<8)|((246*al)/255);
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
fn approach(v:&mut f32,target:f32,rate:f32)->bool {
 let d=target-*v;
 if d.abs()<0.02 {let changed=*v!=target;*v=target;changed}
 else {*v+=d*rate;true}
}
unsafe fn animate(a:&mut App,h:H) {
 let mut changed=false;
 for i in 0..4 {
  let target=if Some(i)==a.hover_target || a.menu==Some(i) {1.0} else {0.0};
  changed|=approach(&mut a.hover[i],target,0.3);
  if a.pulse[i]>0.0 {a.pulse[i]=(a.pulse[i]-0.06).max(0.0);changed=true;}
 }
 if changed {InvalidateRect(h,null(),1);}
}
unsafe fn tick(a:&mut App,h:H) {
 animate(a,h);
 let mut p=Point::default(); if GetCursorPos(&mut p)==0 {return}
 // Four corners of the primary display, with a small activation zone.
 let w=GetSystemMetrics(0); let ht=GetSystemMetrics(1); let z=sc(5).max(5);
 let corner=if p.x>=0 && p.x<z && p.y>=0 && p.y<z {Some(0)}
 else if p.x>=w-z && p.x<w && p.y>=0 && p.y<z {Some(1)}
 else if p.x>=0 && p.x<z && p.y>=ht-z && p.y<ht {Some(2)}
 else if p.x>=w-z && p.x<w && p.y>=ht-z && p.y<ht {Some(3)} else {None};
 if corner!=a.active {a.active=corner;a.entered=Instant::now();a.fired=false;}
 if let Some(i)=corner {
  if !a.fired && a.entered.elapsed()>=Duration::from_millis(a.config.dwell as u64) {
   a.fired=true;
   let kind=a.config.actions[i]; let path=a.config.paths[i].clone();
   if kind!=ACT_NONE {
    // Screenshots first, effects after, so the feedback is not inside the capture.
    if kind==ACT_SHOT_DESKTOP || kind==ACT_SHOT_WINDOW {action(a,h,kind,&path);flash(a,i);}
    else {flash(a,i);action(a,h,kind,&path);}
   }
  }
 }
}
unsafe fn choose(a:&mut App,h:H,i:usize,j:usize) {
 a.menu=None;
 if j<8 {
  if j==ACT_OPEN_FILE {
   match pick_file(h) {Some(p)=>a.config.paths[i]=p,None=>{InvalidateRect(h,null(),1);return}}
  } else if j==ACT_OPEN_FOLDER {
   match pick_folder(h) {Some(p)=>a.config.paths[i]=p,None=>{InvalidateRect(h,null(),1);return}}
  }
  a.config.actions[i]=j;
 } else {
  match browse_exe(h) {Some(p)=>{a.config.paths[i]=p;a.config.actions[i]=ACT_LAUNCH;},None=>{InvalidateRect(h,null(),1);return}}
 }
 a.pulse[i]=1.0;
 if let Err(e)=save(&a.config) {set_status(a,&format!("Could not save settings: {e}"));}
 InvalidateRect(h,null(),1);
}
unsafe fn toggle_startup(a:&mut App) {
 let target=!a.startup_on;
 match set_startup(target) {
  Ok(())=>{a.startup_on=startup_enabled();set_status(a,if a.startup_on {"Corner Pilot will run at Windows startup."} else {"Corner Pilot will not run at Windows startup."});}
  Err(e)=>{a.startup_on=startup_enabled();set_status(a,&format!("Startup setting failed: {e}"));}
 }
}
unsafe fn save_ui(a:&mut App) {
 let dwell=edit_text(a.dwell).trim().parse::<u32>().ok();
 let Some(d)=dwell else {set_status(a,"Enter a valid hold time in milliseconds.");return};
 if !(100..=5000).contains(&d) {set_status(a,"Hold time must be between 100 and 5000 ms.");return}
 a.config.dwell=d;
 match save(&a.config) {
  Ok(())=>set_status(a,"Settings saved. Corners are active."),
  Err(e)=>set_status(a,&format!("Could not save settings: {e}"))
 }
}
unsafe fn center(h:H) {
 let mut r=Rect::default();
 if GetWindowRect(h,&mut r)==0 {return}
 let w=r.right-r.left; let ht=r.bottom-r.top;
 let sw=GetSystemMetrics(0); let sh=GetSystemMetrics(1);
 let x=((sw-w)/2).max(0); let y=((sh-ht)/2).max(0);
 SetWindowPos(h,0,x,y,0,0,0x0001|0x0004); // NOSIZE | NOZORDER
}
unsafe fn show_window(h:H) {
 center(h);
 ShowWindow(h,9);
 SetForegroundWindow(h);
}
unsafe extern "system" fn wnd(h:H,m:u32,w:usize,l:isize)->isize {
 if APP.is_null() {return DefWindowProcW(h,m,w,l)}
 // Popup menus can dispatch messages recursively. Ignore timer ticks during menu interaction.
 match m {
  0x0001=>{(*APP).wnd=h;build(h,&mut *APP);SetTimer(h,1,30,None);0},
  0x000F=>{
   let mut ps:Paint=std::mem::zeroed();
   let dc=BeginPaint(h,&mut ps);
   paint(&*APP,dc);
   EndPaint(h,&ps); 0
  },
  0x0014=>1, // WM_ERASEBKGND: the paint handler covers the client area
  0x0133=>{ // WM_CTLCOLOREDIT
   let dc=w as H;
   SetTextColor(dc,rgb(0xE8,0xEC,0xF4));
   SetBkColor(dc,rgb(0x13,0x19,0x26));
   (*APP).edit_brush
  },
  0x0200=>{ // WM_MOUSEMOVE
   let x=(l & 0xffff) as i16 as i32; let y=((l>>16) & 0xffff) as i16 as i32;
   let a=&mut *APP;
   let old=(a.hover_target,a.menu_hover);
   a.hover_target=if a.menu.is_some() {None} else {(0..4).find(|&i|inside(zone_rect(i),x,y))};
   a.menu_hover=a.menu.and_then(|ci|(0..MENU_ITEMS.len()).find(|&j|inside(menu_item_rect(ci,j),x,y)));
   if !a.tracking {
    let mut t=TrackMouse {hwnd:h,flags:2,..Default::default()}; // TME_LEAVE
    t.size=std::mem::size_of::<TrackMouse>() as u32;
    TrackMouseEvent(&mut t); a.tracking=true;
   }
   let hand=(0..4).any(|i|inside(zone_rect(i),x,y)) || a.menu_hover.is_some() || inside(toggle_rect(),x,y) || inside(save_rect(),x,y);
   let cursor=if hand {32649usize} else {32512usize}; // IDC_HAND / IDC_ARROW
   SetCursor(LoadCursorW(0,cursor as *const W));
   if (a.hover_target,a.menu_hover)!=old {InvalidateRect(h,null(),1);}
   0
  },
  0x02A3=>{ // WM_MOUSELEAVE
   let a=&mut *APP; a.hover_target=None; a.menu_hover=None; a.tracking=false;
   InvalidateRect(h,null(),1); 0
  },
  0x0008=>{ // WM_KILLFOCUS: a click outside the app closes the menu
   let a=&mut *APP;
   if a.menu.is_some() {a.menu=None;InvalidateRect(h,null(),1);}
   0
  },
  0x0201=>{ // WM_LBUTTONDOWN
   let x=(l & 0xffff) as i16 as i32; let y=((l>>16) & 0xffff) as i16 as i32;
   let a=&mut *APP;
   if let Some(ci)=a.menu {
    let hit=(0..MENU_ITEMS.len()).find(|&j|inside(menu_item_rect(ci,j),x,y));
    match hit {
     Some(j)=>choose(a,h,ci,j),
     None=>{a.menu=None;InvalidateRect(h,null(),1);}
    }
   } else if let Some(ci)=(0..4).find(|&i|inside(zone_rect(i),x,y)) {
    a.menu=Some(ci); a.menu_hover=None; InvalidateRect(h,null(),1);
   } else if inside(toggle_rect(),x,y) {
    toggle_startup(a);
   } else if inside(save_rect(),x,y) {
    save_ui(a);
   }
   0
  },
  0x0100=>{ // WM_KEYDOWN
   if w==0x1B { // VK_ESCAPE
    let a=&mut *APP;
    if a.menu.is_some() {a.menu=None;InvalidateRect(h,null(),1);}
   } 0
  },
  0x8001=>{show_window(h);0}, // reopen request from a second instance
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
  let _=CoInitializeEx(null_mut(),0x2); // STA for the shortcut COM calls
  let mutex_name=wide("CornerPilotSingleInstance");
  if OpenMutexW(0x00100000,0,mutex_name.as_ptr())!=0 {
   // Already running: bring the existing window back instead of starting twice.
   let hwnd=FindWindowW(wide("CornerPilotWindow").as_ptr(),null());
   if hwnd!=0 {PostMessageW(hwnd,0x8001,0,0);}
   return;
  }
  let _mutex=CreateMutexW(null(),0,mutex_name.as_ptr());
  let startup_launch=std::env::args().any(|a|a=="--startup");
  SetProcessDPIAware();
  {
   let screen=GetDC(0);
   let dpi=if screen!=0 {GetDeviceCaps(screen,88)} else {96};
   if screen!=0 {ReleaseDC(0,screen);}
   SCALE=(dpi as f32/96.0).clamp(0.75,3.0);
  }
  migrate_legacy_startup();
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
  let mut a=Box::new(App {config:load(),dwell:0,wnd:0,startup_on:startup_enabled(),status_msg:String::from("Ready. Settings apply after saving."),
   font_title:0,font_text:0,font_small:0,font_btn:0,edit_brush:0,bg_dc:0,bg_bits:null_mut(),
   flash:0,flash_dc:0,flash_bits:null_mut(),flash_start:Instant::now(),flash_active:false,flash_corner:0,
   toast:0,preview:0,shot_w:0,shot_h:0,shot_pixels:Vec::new(),shot_path:String::new(),font:0,
   shutter:0,shutter_start:Instant::now(),shutter_active:false,shutter_wav:shutter_wav(),
   neon:0,neon_dc:0,neon_bmp:0,neon_bits:null_mut(),neon_w:0,neon_h:0,neon_start:Instant::now(),neon_active:false,
   active:None,entered:Instant::now(),fired:false,instance:inst,
   hover:[0.0;4],hover_target:None,tracking:false,menu:None,menu_hover:None,pulse:[0.0;4]});
  APP=&mut *a;
  a.font_title=CreateFontW(-sc(30),0,0,0,700,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
  a.font_text=CreateFontW(-sc(16),0,0,0,400,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
  a.font_small=CreateFontW(-sc(14),0,0,0,400,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
  a.font_btn=CreateFontW(-sc(16),0,0,0,600,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
  a.font=CreateFontW(-sc(36),0,0,0,600,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
  a.edit_brush=CreateSolidBrush(rgb(0x13,0x19,0x26));
  {
   let screen=GetDC(0);
   let bg_dc=CreateCompatibleDC(screen);
   let mut bits:*mut c_void=null_mut();
   let info=Bmi {header:BmiHeader {size:40,width:cw(),height:-ch(),planes:1,bits:32,compression:0,image_size:(cw()*ch()*4) as u32,x:0,y:0,used:0,important:0}, colors:[0]};
   let bg_bmp=CreateDIBSection(screen,&info,0,&mut bits,0,0);
   ReleaseDC(0,screen);
   if bg_dc!=0 && bg_bmp!=0 {SelectObject(bg_dc,bg_bmp);a.bg_dc=bg_dc;a.bg_bits=bits as *mut u32;render_bg(&mut *a);}
  }
  let style=0x00CA0000u32;
  let mut wr=Rect {left:0,top:0,right:cw(),bottom:ch()};
  AdjustWindowRect(&mut wr,style,0);
  let h=CreateWindowExW(0,class.as_ptr(),wide("Corner Pilot").as_ptr(),style,0x80000000u32 as i32,0x80000000u32 as i32,wr.right-wr.left,wr.bottom-wr.top,0,0,inst,null_mut());
  if h==0 {APP=null_mut();return}
  center(h);
  let dark:i32=1;
  // Try both attribute IDs: 20 on current builds, 19 on older Windows 10.
  DwmSetWindowAttribute(h,20,&dark as *const i32 as *const c_void,4);
  DwmSetWindowAttribute(h,19,&dark as *const i32 as *const c_void,4);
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
  if !startup_launch {ShowWindow(h,1);UpdateWindow(h);}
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
 #[test]
 fn legacy_actions_map_to_new_kinds() {
  assert_eq!(legacy_action(0),ACT_NONE);
  assert_eq!(legacy_action(1),ACT_LAUNCH);
  assert_eq!(legacy_action(2),ACT_SHOT_DESKTOP);
  assert_eq!(legacy_action(3),ACT_MENU);
 }
 #[test]
 fn shortcut_writes_lnk_file() {
  unsafe {
   let _=CoInitializeEx(null_mut(),0x2);
   let p=std::env::temp_dir().join("corner-pilot-shortcut-test.lnk");
   let _=fs::remove_file(&p);
   let r=create_shortcut(&p);
   assert!(r.is_ok(),"{r:?}");
   assert!(p.exists());
   let _=fs::remove_file(&p);
  }
 }
}
