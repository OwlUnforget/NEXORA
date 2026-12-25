# NEXORA

NEXORA is an early Windows desktop browser prototype built with Rust and WebView2 through Wry.

## Current 0.2.0 prototype

- Native desktop window created by Rust (Tao).
- WebView2-powered page surface (Wry).
- Purple navigation chrome with back, forward, reload, home, address/search input.
- Multiple independent tabs: create, switch, and close tabs.
- Search uses Google when the input is not a URL.
- x64 Windows release workflow and Inno Setup installer definition.

## Planned features

Bookmarks, browsing history, downloads UI, private mode, and tracking protection are not implemented yet.

## Build on Windows

GitHub Actions builds the Windows installer. Open the Actions tab and run "Build NEXORA for Windows" using Run workflow.

## Architecture note

The application logic and desktop shell are Rust. The navigation strip is embedded HTML/CSS inside a Wry WebView; websites are rendered by the installed Microsoft Edge WebView2 runtime. This is not a Chromium engine written from scratch.
