# NEXORA

NEXORA is a Windows desktop browser prototype built with Rust, Tao and Wry, using the Microsoft Edge WebView2 runtime for website rendering.

## Current 0.2.0 development build

- Rust desktop shell and purple navigation interface.
- WebView2-powered website rendering.
- Multiple independent tabs: create, switch and close.
- Tab titles follow the website document title.
- Address bar follows navigation in the active tab.
- Google search for text queries and direct URL navigation.
- Intercepted popup/new-window links are opened in a new NEXORA tab.
- Local browser history (up to 300 distinct recent URLs) and bookmarks, stored in the WebView2 profile.
- Keyboard shortcuts: Ctrl+T new tab, Ctrl+W close tab, Ctrl+L focus address bar, Ctrl+R reload, Ctrl+D bookmark, Ctrl+H history.
- Windows x64 installer workflow with WebView2 Runtime bootstrapper.

## Still planned

Downloads manager, private browsing profiles, settings, search-engine selection, permission controls, and privacy/tracking protection are not complete. This is an actively developed browser shell, not a replacement Chromium engine.

## Build

Open GitHub Actions and run **Build NEXORA for Windows**. Download the `NEXORA-Setup-x64` artifact after a successful run.

## Architecture

The application logic and desktop shell are Rust. The browser navigation strip is embedded HTML/CSS hosted by Wry. Websites are rendered by the installed Microsoft Edge WebView2 runtime; the rendering engine itself is not written in Rust.
