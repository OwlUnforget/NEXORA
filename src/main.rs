#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopBuilder},
    window::WindowBuilder,
};
use url::Url;
use wry::{webview::WebView, Rect, WebViewBuilder};

const CHROME_HEIGHT: f64 = 104.0;
const HOME: &str = "https://www.google.com";

const CHROME_HTML: &str = r##"<!doctype html>
<html lang="ru"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<style>
:root{color-scheme:dark;--bg:#171321;--panel:#211a31;--line:#382b50;--accent:#a879ff;--text:#f4efff;--muted:#a99bbd}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--text);font:14px Segoe UI,Arial,sans-serif;user-select:none}
.tabs{height:38px;display:flex;align-items:center;padding:5px 10px;gap:7px;background:#120f1b;border-bottom:1px solid var(--line)}
.tab{height:28px;min-width:150px;max-width:240px;padding:6px 12px;border-radius:8px 8px 0 0;background:var(--panel);color:var(--text);border:1px solid var(--line);border-bottom:0}
.brand{margin-left:auto;color:var(--muted);font-weight:700;letter-spacing:2px}
.toolbar{height:58px;display:flex;align-items:center;gap:8px;padding:8px 12px;background:var(--bg)}
button{height:34px;min-width:36px;border:1px solid var(--line);border-radius:9px;background:var(--panel);color:var(--text);font-size:16px;cursor:pointer}
button:hover{border-color:var(--accent);background:#302342}.address-wrap{display:flex;align-items:center;gap:8px;flex:1;height:38px;padding:0 12px;border:1px solid var(--line);border-radius:12px;background:#100d18}
.lock{color:#b89aff}.address{width:100%;border:0;outline:0;background:transparent;color:var(--text);font:14px Segoe UI,Arial,sans-serif;user-select:text}
.address::placeholder{color:#897d9b}.go{background:#7044b8;border-color:#8d61d3;padding:0 16px;font-size:13px;font-weight:600}
</style></head><body>
<div class="tabs"><div class="tab">✦ &nbsp; New tab</div><div class="brand">NEXORA</div></div>
<div class="toolbar"><button title="Назад" onclick="send('back')">‹</button><button title="Вперёд" onclick="send('forward')">›</button><button title="Обновить" onclick="send('reload')">↻</button>
<div class="address-wrap"><span class="lock">✦</span><input id="address" class="address" placeholder="Введите адрес или поисковый запрос" autocomplete="off" spellcheck="false" onkeydown="if(event.key==='Enter')go()"></div>
<button class="go" onclick="go()">Перейти</button><button title="Домой" onclick="send('home')">⌂</button></div>
<script>
function send(value){if(window.ipc)window.ipc.postMessage(value)}
function go(){const e=document.getElementById('address');if(e.value.trim())send('navigate:'+e.value.trim())}
</script></body></html>"##;

fn normalize_target(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() { return HOME.to_string(); }
    if value.starts_with("http://") || value.starts_with("https://") { return value.to_string(); }
    if value.contains('.') && !value.contains(' ') { return format!("https://{value}"); }
    format!("https://www.google.com/search?q={}", value.replace(' ', "+"))
}

fn set_bounds(webview: &WebView, width: f64, height: f64, top: f64) {
    let content_height = (height - top).max(100.0);
    let _ = webview.set_bounds(Rect {
        position: LogicalPosition::new(0.0, top).into(),
        size: LogicalSize::new(width.max(320.0), content_height).into(),
    });
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<String>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("NEXORA")
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(720.0, 480.0))
        .build(&event_loop)
        .expect("Не удалось создать окно NEXORA");

    let proxy = event_loop.create_proxy();
    let chrome = WebViewBuilder::new()
        .with_html(CHROME_HTML)?
        .with_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(1280.0, CHROME_HEIGHT).into(),
        })
        .with_ipc_handler(move |request| {
            let _ = proxy.send_event(request.body().to_string());
        })
        .build_as_child(&window)?;

    let page = WebViewBuilder::new()
        .with_url(HOME)?
        .with_bounds(Rect {
            position: LogicalPosition::new(0.0, CHROME_HEIGHT).into(),
            size: LogicalSize::new(1280.0, 716.0).into(),
        })
        .build_as_child(&window)?;

    let mut webviews = (chrome, page);
    let mut last_size = (1280.0, 820.0);
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(command) => {
                if command == "back" { let _ = webviews.1.evaluate_script("history.back()"); }
                else if command == "forward" { let _ = webviews.1.evaluate_script("history.forward()"); }
                else if command == "reload" { let _ = webviews.1.evaluate_script("location.reload()"); }
                else if command == "home" { let _ = webviews.1.load_url(HOME); }
                else if let Some(target) = command.strip_prefix("navigate:") {
                    let target = normalize_target(target);
                    if Url::parse(&target).is_ok() { let _ = webviews.1.load_url(&target); }
                }
            }
            Event::WindowEvent { event: WindowEvent::Resized(size), .. } => {
                let width = size.width as f64;
                let height = size.height as f64;
                if (width, height) != last_size {
                    last_size = (width, height);
                    let _ = webviews.0.set_bounds(Rect {
                        position: LogicalPosition::new(0.0, 0.0).into(),
                        size: LogicalSize::new(width, CHROME_HEIGHT).into(),
                    });
                    set_bounds(&webviews.1, width, height, CHROME_HEIGHT);
                }
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *control_flow = ControlFlow::Exit,
            _ => {}
        }
    });
}
