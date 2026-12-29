#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Window, WindowBuilder},
};
use std::{
    fs::{create_dir_all, OpenOptions},
    io::Write,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use discord_rich_presence::{activity::{self, Timestamps}, DiscordIpc, DiscordIpcClient};
use url::Url;
use wry::{NewWindowResponse, Rect, WebView, WebViewBuilder};

const CHROME_HEIGHT: f64 = 92.0;
const HOME: &str = "https://www.google.com";
const DISCORD_APP_ID: &str = "1587461379055550556";

fn diagnostic_log(message: &str) {
    let base = std::env::var_os("APPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("NEXORA");
    if create_dir_all(&dir).is_err() {
        return;
    }
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("diagnostics.log"))
    {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let _ = writeln!(file, "{} | {}", elapsed, message);
    }
}

fn start_discord_presence() -> (Arc<AtomicBool>, JoinHandle<()>) {
    let started_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;
    let running = Arc::new(AtomicBool::new(true));
    let worker_running = Arc::clone(&running);

    let handle = thread::spawn(move || {
        while worker_running.load(Ordering::SeqCst) {
            let mut client = DiscordIpcClient::new(DISCORD_APP_ID);

            if client.connect().is_ok() {
                while worker_running.load(Ordering::SeqCst) {
                    let presence = activity::Activity::new()
                        .details("Использует NEXORA")
                        .state("Просматривает интернет")
                        .timestamps(Timestamps::new().start(started_at));

                    if client.set_activity(presence).is_err() {
                        break;
                    }

                    for _ in 0..15 {
                        if !worker_running.load(Ordering::SeqCst) {
                            break;
                        }
                        thread::sleep(Duration::from_secs(1));
                    }
                }

                let _ = client.clear_activity();
                let _ = client.close();
            }

            for _ in 0..5 {
                if !worker_running.load(Ordering::SeqCst) {
                    break;
                }
                thread::sleep(Duration::from_secs(1));
            }
        }
    });

    (running, handle)
}

const CHROME_HTML: &str = r##"<!doctype html>
<html lang="ru"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<style>
:root{color-scheme:dark;--bg:#111016;--top:#251532;--top2:#1d1228;--line:#3a2948;--accent:#a879ff;--text:#f4effa;--muted:#a99bb8}
*{box-sizing:border-box}body{margin:0;background:var(--top2);color:var(--text);font:13px "Segoe UI",Arial,sans-serif;user-select:none;overflow:hidden}
.tabs{height:40px;display:flex;align-items:center;padding:4px 9px 0;gap:7px;background:var(--top);border-bottom:1px solid #382448}
.tab-list{display:flex;align-items:center;gap:5px;min-width:0;overflow-x:auto;scrollbar-width:none;height:100%}.tab-list::-webkit-scrollbar{display:none}
.tab{height:32px;display:flex;align-items:center;gap:8px;min-width:125px;max-width:225px;padding:0 9px 0 12px;border:1px solid transparent;border-bottom:0;border-radius:8px 8px 0 0;background:#21152c;color:#b9a9c8;cursor:pointer}.tab.active{background:var(--bg);border-color:#49335d;color:var(--text)}
.tab-title{white-space:nowrap;overflow:hidden;text-overflow:ellipsis;flex:1;text-align:left}.tab-close{border:0;background:transparent;color:#a99bb8;border-radius:5px;min-width:20px;height:22px;padding:0;cursor:pointer;font-size:16px}.tab-close:hover{background:#49305e;color:white}
.add-tab{height:28px;min-width:28px;border:0;background:transparent;color:#e0cefa;border-radius:7px;font-size:20px;cursor:pointer}.add-tab:hover{background:#49305e}
.brand{margin-left:auto;padding:0 12px;color:#d9c6f0;font-size:11px;font-weight:700;letter-spacing:2px;white-space:nowrap}
.toolbar{height:52px;display:flex;align-items:center;gap:5px;padding:6px 10px;background:var(--bg)}
button{height:34px;min-width:34px;border:1px solid transparent;border-radius:8px;background:transparent;color:#d9cde5;font-size:17px;cursor:pointer}button:hover{background:#2b2038;border-color:#463353;color:white}button:active{background:#382747}
button:focus-visible,.tab:focus-visible{outline:2px solid var(--accent);outline-offset:2px}.nav{height:34px;min-width:34px;padding:0;display:grid;place-items:center;font-size:19px}
.nav small{display:none}
.address-wrap{display:flex;align-items:center;gap:9px;flex:1;height:36px;padding:0 13px;border:1px solid #3c3048;border-radius:18px;background:#0d0b12}.address-wrap:focus-within{border-color:#9c70d0}
.lock{color:#b89aff;font-size:15px}.address{width:100%;border:0;outline:none!important;box-shadow:none!important;background:transparent;color:var(--text);font:13px "Segoe UI",Arial,sans-serif;user-select:text}.address:focus{outline:none!important;box-shadow:none!important}.address::placeholder{color:#897d98}
.go{height:34px;min-width:34px;width:34px;padding:0;border-radius:50%;background:#7448a8;border-color:#8759bc;color:white;font-size:16px;font-weight:600}.go:hover{background:#8658bd}
.panel{position:absolute;z-index:20;right:12px;top:98px;width:340px;max-height:65vh;overflow:auto;padding:14px;background:#1d1727;border:1px solid var(--line);border-radius:12px;box-shadow:0 8px 24px #0006}.panel h3{margin:4px 0 10px}.panel button{height:auto;min-width:0;padding:8px;margin:3px;text-align:left;font-size:12px}.panel .entry{display:block;width:100%;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
@media(max-width:900px){.brand{display:none}.toolbar{gap:3px;padding:6px}.address-wrap{padding:0 9px}}@media(max-width:620px){.tab{min-width:105px}.toolbar{gap:2px;padding:5px}.nav{min-width:30px}.lock{display:none}.address{font-size:12px}}
</style></head><body>
<div class="tabs"><div id="tabList" class="tab-list"></div><button class="add-tab" title="Новая вкладка (Ctrl+T)" onclick="send('new_tab')">+</button><div class="brand">NEXORA</div></div>
<div class="toolbar"><button class="nav" title="Назад" aria-label="Назад" onclick="send('back')">‹</button><button class="nav" title="Вперёд" aria-label="Вперёд" onclick="send('forward')">›</button><button class="nav" title="Обновить" aria-label="Обновить страницу" onclick="send('reload')">↻</button>
<div class="address-wrap"><span class="lock">✦</span><input id="address" class="address" aria-label="Адрес сайта или поисковый запрос" placeholder="Введите адрес или поисковый запрос" autocomplete="off" spellcheck="false" onkeydown="if(event.key==='Enter')go()"></div>
<button class="go" title="Перейти" aria-label="Перейти" onclick="go()">➜</button><button class="nav" title="Главная страница" aria-label="Главная страница" onclick="send('home')">⌂</button><button class="nav" title="Добавить или убрать закладку (Ctrl+D)" aria-label="Закладки" onclick="toggleBookmark()">☆</button><button class="nav" title="История и закладки" aria-label="История и закладки" onclick="togglePanel()">☷</button></div><div id="panel" class="panel" hidden></div>
<script>
function send(value){if(window.ipc)window.ipc.postMessage(value)}
let currentUrl='https://www.google.com',currentTitle='Новая вкладка';
function syncPage(url,title){currentUrl=url||currentUrl;currentTitle=title||currentTitle;const a=document.getElementById('address');if(document.activeElement!==a)a.value=currentUrl;const t=document.querySelector('.tab.active .tab-title');if(t&&currentTitle)t.textContent=currentTitle;recordHistory(currentUrl,currentTitle)}
let lastHistoryUrl='';
function recordHistory(url,title){if(!url||!/^https?:/.test(url)||url===lastHistoryUrl)return;lastHistoryUrl=url;let stored;try{stored=JSON.parse(localStorage.getItem('nexora_history')||'[]')}catch(_){stored=[]}const unique=new Map();unique.set(url,{url,title:title||url,time:Date.now()});for(const item of stored){if(item&&item.url&&!unique.has(item.url)&&unique.size<300)unique.set(item.url,item)}localStorage.setItem('nexora_history',JSON.stringify([...unique.values()]))}
function toggleBookmark(){let b=JSON.parse(localStorage.getItem('nexora_bookmarks')||'[]');let i=b.findIndex(x=>x.url===currentUrl);if(i>=0)b.splice(i,1);else b.unshift({url:currentUrl,title:currentTitle});localStorage.setItem('nexora_bookmarks',JSON.stringify(b));renderPanel('bookmarks')}
function togglePanel(){const p=document.getElementById('panel');p.hidden=!p.hidden;if(!p.hidden)renderPanel('history')}
function renderPanel(mode){const p=document.getElementById('panel');const key=mode==='history'?'nexora_history':'nexora_bookmarks';let items=JSON.parse(localStorage.getItem(key)||'[]');p.innerHTML='<h3>'+(mode==='history'?'История посещений':'Закладки')+'</h3><button onclick="renderPanel(\'history\')">История</button><button onclick="renderPanel(\'bookmarks\')">Закладки</button><button onclick="localStorage.removeItem(\'nexora_history\');renderPanel(\'history\')">Очистить историю</button><hr>';items.forEach(x=>{const b=document.createElement('button');b.className='entry';b.textContent=x.title+' — '+x.url;b.onclick=()=>{document.getElementById('address').value=x.url;go();p.hidden=true};p.appendChild(b)})}
document.addEventListener('keydown',e=>{if(!e.ctrlKey)return;const k=e.key.toLowerCase();if(k==='t'){e.preventDefault();send('new_tab')}else if(k==='w'){e.preventDefault();send('close_active')}else if(k==='l'){e.preventDefault();document.getElementById('address').focus();document.getElementById('address').select()}else if(k==='d'){e.preventDefault();toggleBookmark()}else if(k==='h'){e.preventDefault();togglePanel()}else if(k==='r'){e.preventDefault();send('reload')}});
function go(){const e=document.getElementById('address');if(e.value.trim())send('navigate:'+e.value.trim())}
function updateTabs(tabs,active){
 const list=document.getElementById('tabList');list.innerHTML='';
 tabs.forEach((title,index)=>{
  const tab=document.createElement('div');tab.className='tab'+(index===active?' active':'');
  tab.onclick=()=>send('switch_tab:'+index);
  const label=document.createElement('span');label.className='tab-title';label.textContent=title;tab.appendChild(label);
  const close=document.createElement('button');close.className='tab-close';close.title='Закрыть вкладку';close.textContent='×';
  close.onclick=(event)=>{event.stopPropagation();send('close_tab:'+index)};tab.appendChild(close);list.appendChild(tab);
 });
}
</script></body></html>"##;


const START_HTML: &str = r##"<!doctype html>
<html lang="ru"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>NEXORA — Главная</title>
<style>
:root{color-scheme:dark;--bg:#100d15;--surface:#1b1523;--line:#382747;--accent:#a879ff;--text:#f4effa;--muted:#a99bb8}
*{box-sizing:border-box}body{margin:0;min-height:100vh;background:var(--bg);color:var(--text);font:15px "Segoe UI",Arial,sans-serif;display:flex;align-items:center;justify-content:center;user-select:none}
main{width:min(700px,calc(100% - 36px));text-align:center;margin:40px auto}.logo{font-size:clamp(42px,8vw,64px);font-weight:750;letter-spacing:8px;color:#e9dcff}
.tagline{color:var(--muted);margin:8px 0 32px;font-size:14px}form{display:flex;gap:8px;padding:6px;background:#17121e;border:1px solid #463452;border-radius:14px}form:focus-within{border-color:var(--accent)}
input{flex:1;min-width:0;border:0;outline:0;background:transparent;color:var(--text);font:15px "Segoe UI",Arial;padding:9px 12px;user-select:text}input::placeholder{color:#897d98}
button{border:0;border-radius:10px;background:#7448a8;color:white;padding:0 20px;font-weight:600;font-size:13px;cursor:pointer}button:hover{background:#8658bd}
h2{font-size:11px;color:var(--muted);font-weight:650;letter-spacing:1.4px;text-align:left;margin:34px 0 13px 3px}.shortcuts{display:grid;grid-template-columns:repeat(4,1fr);gap:10px}
.shortcut{min-height:82px;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:9px;background:var(--surface);border:1px solid var(--line);border-radius:12px;color:var(--text);cursor:pointer}.shortcut:hover{background:#241b30;border-color:#76549a}
.symbol{width:29px;height:29px;border-radius:9px;display:grid;place-items:center;background:#342441;color:#d8c2ff;font-size:16px;font-weight:700}.shortcut span:last-child{font-size:12px}
.footer{margin-top:30px;color:#756984;font-size:11px}@media(max-width:520px){.shortcuts{grid-template-columns:repeat(2,1fr)}form{gap:5px}button{padding:0 14px}}
</style></head><body><main>
<div class="logo">NEXORA</div><div class="tagline">Ваш интернет. Просто и удобно.</div>
<form onsubmit="event.preventDefault();search()"><input id="q" aria-label="Поиск или адрес сайта" placeholder="Найти в интернете или ввести адрес сайта" autocomplete="off" autofocus><button type="submit">Найти</button></form>
<h2>БЫСТРЫЙ ДОСТУП</h2><div class="shortcuts">
<div class="shortcut" onclick="openSite('https://www.google.com')"><span class="symbol">G</span><span>Google</span></div>
<div class="shortcut" onclick="openSite('https://www.youtube.com')"><span class="symbol">▶</span><span>YouTube</span></div>
<div class="shortcut" onclick="openSite('https://wikipedia.org')"><span class="symbol">W</span><span>Wikipedia</span></div>
<div class="shortcut" onclick="openSite('https://github.com')"><span class="symbol">⌘</span><span>GitHub</span></div>
</div><div class="footer">NEXORA Browser · Быстрый старт</div></main>
<script>
function send(v){if(window.ipc)window.ipc.postMessage(v)}
function search(){const v=document.getElementById('q').value.trim();if(v)send('navigate:'+v)}
function openSite(url){send('navigate:'+url)}
document.getElementById('q').addEventListener('keydown',e=>{if(e.key==='Enter')search()});
</script></body></html>"##;

struct Page {
    view: WebView,
    label: String,
    id: usize,
    url: String,
}

fn normalize_target(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() { return HOME.to_string(); }
    if value.starts_with("http://") || value.starts_with("https://") { return value.to_string(); }
    if value.contains('.') && !value.contains(' ') { return format!("https://{value}"); }
    format!("https://www.google.com/search?q={}", value.replace(' ', "+"))
}

fn label_for_target(target: &str) -> String {
    Url::parse(target)
        .ok()
        .and_then(|url| url.host_str().map(str::to_string))
        .unwrap_or_else(|| "Новая вкладка".to_string())
}

fn js_quote(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn update_tab_ui(chrome: &WebView, pages: &[Page], active: usize) {
    let labels = pages.iter()
        .map(|page| js_quote(&page.label))
        .collect::<Vec<_>>()
        .join(",");
    let script = format!("updateTabs([{}],{});", labels, active);
    let _ = chrome.evaluate_script(&script);
    if let Some(page) = pages.get(active) {
        let sync = format!("syncPage({},{});", js_quote(&page.url), js_quote(&page.label));
        let _ = chrome.evaluate_script(&sync);
    }
}

fn create_page(
    window: &Window,
    proxy: tao::event_loop::EventLoopProxy<String>,
    target: &str,
    width: f64,
    height: f64,
    visible: bool,
    page_id: usize,
) -> wry::Result<Page> {
    let title_proxy = proxy.clone();
    let load_proxy = proxy.clone();
    let new_window_proxy = proxy.clone();
    let diagnostic_proxy = proxy.clone();
    let builder = WebViewBuilder::new()
        .with_background_color((17, 16, 22, 255))
        .with_initialization_script("window.addEventListener('keydown',e=>{if(!e.ctrlKey)return;const k=e.key.toLowerCase();if(['t','w','r','d','h'].includes(k)){e.preventDefault();e.stopPropagation();window.ipc&&window.ipc.postMessage('shortcut:'+k)}},true);")
        .with_document_title_changed_handler(move |title| {
            let _ = title_proxy.send_event(format!("page_title:{}:{}", page_id, title));
        })
        .with_on_page_load_handler(move |event, url| {
            let state = match event {
                wry::PageLoadEvent::Started => "started",
                wry::PageLoadEvent::Finished => "finished",
            };
            let _ = load_proxy.send_event(format!("diagnostic:page_load_{}:{}:{}", state, page_id, url));
            if matches!(event, wry::PageLoadEvent::Started) && url != "about:blank" {
                let _ = load_proxy.send_event(format!("page_url:{}:{}", page_id, url));
            }
        })
        .with_new_window_req_handler(move |url, _| {
            let _ = new_window_proxy.send_event(format!("new_window:{}", url));
            NewWindowResponse::Deny
        })
        // Initialize WebView2 while visible: hidden-at-creation controllers can remain blank.
        .with_visible(true)
        .with_bounds(Rect {
            position: if visible {
                LogicalPosition::new(0.0, CHROME_HEIGHT).into()
            } else {
                LogicalPosition::new(-width.max(320.0) - 8.0, CHROME_HEIGHT).into()
            },
            size: if visible {
                LogicalSize::new(width.max(320.0), (height - CHROME_HEIGHT).max(100.0)).into()
            } else {
                LogicalSize::new(1.0, 1.0).into()
            },
        })
        .with_ipc_handler(move |request| {
            let _ = proxy.send_event(request.body().to_string());
        });
    let builder = if target == HOME { builder.with_html(START_HTML) } else { builder.with_url(target) };
    let view = builder.build_as_child(window)?;
    let _ = diagnostic_proxy.send_event(format!("diagnostic:webview_created:{}:visible={}:{}", page_id, visible, target));
    if !visible {
        let _ = view.set_visible(false);
        let _ = view.set_bounds(Rect {
            position: LogicalPosition::new(0.0, CHROME_HEIGHT).into(),
            size: LogicalSize::new(width.max(320.0), (height - CHROME_HEIGHT).max(100.0)).into(),
        });
    }
    Ok(Page { view, label: label_for_target(target), id: page_id, url: target.to_string() })
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<String>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("NEXORA")
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(720.0, 480.0))
        .with_maximized(true)
        .build(&event_loop)
        .expect("Не удалось создать окно NEXORA");

    // Tao reports window sizes in physical pixels. Wry child bounds below
    // are logical coordinates, so convert once using the current DPI scale.
    let initial_size = window.inner_size().to_logical::<f64>(window.scale_factor());
    let initial_width = initial_size.width;
    let initial_height = initial_size.height;

    let proxy = event_loop.create_proxy();
    let chrome_proxy = proxy.clone();
    let chrome = WebViewBuilder::new()
        .with_background_color((29, 18, 40, 255))
        .with_html(CHROME_HTML)
        .with_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(initial_width, CHROME_HEIGHT).into(),
        })
        .with_ipc_handler(move |request| {
            let _ = chrome_proxy.send_event(request.body().to_string());
        })
        .build_as_child(&window)?;

    let first_page = create_page(&window, proxy.clone(), HOME, initial_width, initial_height, true, 0)?;
    let mut next_page_id = 1usize;
    let mut pages = vec![first_page];
    let mut active = 0usize;
    update_tab_ui(&chrome, &pages, active);
    let mut last_size = (initial_width, initial_height);
    diagnostic_log("application_started");
    // Discord is optional: NEXORA keeps running if the Discord desktop app is closed.
    let (presence_running, presence_handle) = start_discord_presence();
    let mut presence_handle = Some(presence_handle);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(command) => {
                if let Some(message) = command.strip_prefix("diagnostic:") {
                    diagnostic_log(message);
                } else if command == "new_tab" {
                    diagnostic_log("tab_action:new_tab");
                    match create_page(&window, proxy.clone(), HOME, last_size.0, last_size.1, false, next_page_id) {
                        Ok(page) => {
                            next_page_id += 1;
                            // Keep the previous surface visible until the new one is ready to show.
                            pages.push(page);
                            let previous = active;
                            active = pages.len() - 1;
                            let _ = pages[active].view.set_visible(true);
                            let _ = pages[active].view.set_bounds(Rect {
                                position: LogicalPosition::new(0.0, CHROME_HEIGHT).into(),
                                size: LogicalSize::new(last_size.0.max(320.0), (last_size.1 - CHROME_HEIGHT).max(100.0)).into(),
                            });
                            let _ = pages[previous].view.set_visible(false);
                            window.request_redraw();
                            update_tab_ui(&chrome, &pages, active);
                            let _ = pages[active].view.focus();
                        }
                        Err(error) => eprintln!("Не удалось создать вкладку: {error}"),
                    }
                } else if command == "close_active" {
                    let _ = proxy.send_event(format!("close_tab:{}", active));
                } else if let Some(key) = command.strip_prefix("shortcut:") {
                    match key {
                        "t" => { let _ = proxy.send_event("new_tab".to_string()); }
                        "w" => { let _ = proxy.send_event(format!("close_tab:{}", active)); }
                        "r" => { let _ = pages[active].view.evaluate_script("location.reload()"); }
                        "d" => { let _ = chrome.evaluate_script("toggleBookmark()"); }
                        "h" => { let _ = chrome.evaluate_script("togglePanel()"); }
                        _ => {}
                    }
                } else if let Some(target) = command.strip_prefix("new_window:") {
                    let target = if Url::parse(target).is_ok() { target.to_string() } else { HOME.to_string() };
                    match create_page(&window, proxy.clone(), &target, last_size.0, last_size.1, false, next_page_id) {
                        Ok(page) => {
                            next_page_id += 1;
                            // Keep the previous surface visible until the new one is ready to show.
                            pages.push(page);
                            let previous = active;
                            active = pages.len() - 1;
                            let _ = pages[active].view.set_visible(true);
                            let _ = pages[active].view.set_bounds(Rect {
                                position: LogicalPosition::new(0.0, CHROME_HEIGHT).into(),
                                size: LogicalSize::new(last_size.0.max(320.0), (last_size.1 - CHROME_HEIGHT).max(100.0)).into(),
                            });
                            let _ = pages[previous].view.set_visible(false);
                            window.request_redraw();
                            update_tab_ui(&chrome, &pages, active);
                            let _ = pages[active].view.focus();
                        }
                        Err(error) => eprintln!("Не удалось открыть ссылку в новой вкладке: {error}"),
                    }
                } else if let Some(value) = command.strip_prefix("page_title:") {
                    if let Some((id, title)) = value.split_once(':') {
                        if let Ok(id) = id.parse::<usize>() {
                            if let Some(index) = pages.iter().position(|p| p.id == id) {
                                pages[index].label = if title.trim().is_empty() { label_for_target(&pages[index].url) } else { title.to_string() };
                                if index == active {
                                    let script = format!("syncPage({},{});", js_quote(&pages[index].url), js_quote(&pages[index].label));
                                    let _ = chrome.evaluate_script(&script);
                                    update_tab_ui(&chrome, &pages, active);
                                }
                            }
                        }
                    }
                } else if let Some(value) = command.strip_prefix("page_url:") {
                    if let Some((id, url)) = value.split_once(':') {
                        if let Ok(id) = id.parse::<usize>() {
                            if let Some(index) = pages.iter().position(|p| p.id == id) {
                                pages[index].url = url.to_string();
                                if index == active {
                                    let script = format!("syncPage({},{});", js_quote(&pages[index].url), js_quote(&pages[index].label));
                                    let _ = chrome.evaluate_script(&script);
                                }
                            }
                        }
                    }
                } else if let Some(value) = command.strip_prefix("switch_tab:") {
                    if let Ok(index) = value.parse::<usize>() {
                        if index < pages.len() && index != active {
                            diagnostic_log(&format!("tab_action:switch:{}->{}", active, index));
                            // Show the incoming WebView before hiding the outgoing one.
                            // This avoids exposing the parent window during the HWND swap.
                            let previous = active;
                            active = index;
                            let _ = pages[active].view.set_visible(true);
                            let _ = pages[active].view.set_bounds(Rect {
                                position: LogicalPosition::new(0.0, CHROME_HEIGHT).into(),
                                size: LogicalSize::new(last_size.0.max(320.0), (last_size.1 - CHROME_HEIGHT).max(100.0)).into(),
                            });
                            let _ = pages[previous].view.set_visible(false);
                            window.request_redraw();
                            update_tab_ui(&chrome, &pages, active);
                            let _ = pages[active].view.focus();
                        }
                    }
                } else if let Some(value) = command.strip_prefix("close_tab:") {
                    if let Ok(index) = value.parse::<usize>() {
                        if index < pages.len() {
                            diagnostic_log(&format!("tab_action:close:{}:active={}:count={}", index, active, pages.len()));
                            if pages.len() == 1 {
                                let _ = pages[0].view.load_url(HOME);
                                pages[0].label = label_for_target(HOME);
                                pages[0].url = HOME.to_string();
                            } else {
                                if index == active {
                                    // Reveal the replacement tab before destroying the active WebView.
                                    let replacement = if index + 1 < pages.len() { index + 1 } else { index - 1 };
                                    let _ = pages[replacement].view.set_visible(true);
                                    let _ = pages[replacement].view.set_bounds(Rect {
                                        position: LogicalPosition::new(0.0, CHROME_HEIGHT).into(),
                                        size: LogicalSize::new(last_size.0.max(320.0), (last_size.1 - CHROME_HEIGHT).max(100.0)).into(),
                                    });
                                    pages.remove(index);
                                    active = if replacement > index { replacement - 1 } else { replacement };
                                } else {
                                    pages.remove(index);
                                    if index < active { active -= 1; }
                                }
                            }
                            // Force the parent window to repaint after a child WebView is removed.
                            window.request_redraw();
                            update_tab_ui(&chrome, &pages, active);
                            let _ = pages[active].view.focus();
                        }
                    }
                } else if command == "back" {
                    let _ = pages[active].view.evaluate_script("history.back()");
                } else if command == "forward" {
                    let _ = pages[active].view.evaluate_script("history.forward()");
                } else if command == "reload" {
                    let _ = pages[active].view.evaluate_script("location.reload()");
                } else if command == "home" {
                    let _ = pages[active].view.load_html(START_HTML);
                    pages[active].label = label_for_target(HOME);
                    pages[active].url = HOME.to_string();
                    update_tab_ui(&chrome, &pages, active);
                } else if let Some(target) = command.strip_prefix("navigate:") {
                    let target = normalize_target(target);
                    if Url::parse(&target).is_ok() {
                        let _ = pages[active].view.load_url(&target);
                        pages[active].label = label_for_target(&target);
                        pages[active].url = target.clone();
                        update_tab_ui(&chrome, &pages, active);
                    }
                }
            }
            Event::WindowEvent { event: WindowEvent::Resized(size), .. } => {
                // WindowEvent::Resized contains physical pixels. Convert to
                // logical coordinates before passing bounds to WebView2.
                let logical_size = size.to_logical::<f64>(window.scale_factor());
                let width = logical_size.width;
                let height = logical_size.height;
                if (width, height) != last_size {
                    last_size = (width, height);
                    let _ = chrome.set_bounds(Rect {
                        position: LogicalPosition::new(0.0, 0.0).into(),
                        size: LogicalSize::new(width, CHROME_HEIGHT).into(),
                    });
                    for page in &pages {
                        let _ = page.view.set_bounds(Rect {
                            position: LogicalPosition::new(0.0, CHROME_HEIGHT).into(),
                            size: LogicalSize::new(width.max(320.0), (height - CHROME_HEIGHT).max(100.0)).into(),
                        });
                    }
                }
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                presence_running.store(false, Ordering::SeqCst);
                if let Some(handle) = presence_handle.take() {
                    let _ = handle.join();
                }
                *control_flow = ControlFlow::Exit;
            },
            _ => {}
        }
    });
}
