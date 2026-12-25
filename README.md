# NEXORA

NEXORA is an early Windows desktop browser prototype built with Rust and WebView2 through Wry.

## Current 0.1.0 prototype

- Native desktop window created by Rust (Tao).
- WebView2-powered page surface (Wry).
- Purple navigation chrome with back, forward, reload, home, address/search input.
- Search uses Google when the input is not a URL.
- x64 Windows release workflow and Inno Setup installer definition.

This is an early prototype, not yet a feature-complete browser. Multi-tab management, bookmarks, history UI, downloads UI, private mode, and tracking protection are not implemented in this version.

## Build on Windows

GitHub Actions builds the Windows installer automatically. Open the Actions tab and run "Build NEXORA for Windows" using Run workflow.

## Architecture note

The application logic and desktop shell are Rust. The navigation strip is embedded HTML/CSS inside a Wry WebView; websites are rendered by the installed Microsoft Edge WebView2 runtime. This is not a Chromium engine written from scratch.
