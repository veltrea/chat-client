//! chat-client — Native GUI chat client for OpenAI-compatible endpoints.
//! Single binary. Uses macOS WebKit via wry.

use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::WindowBuilder;
use muda::{Menu, Submenu, PredefinedMenuItem};
use wry::WebViewBuilder;

const HTML: &str = include_str!("chat.html");

fn main() {
    let endpoint = std::env::var("ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:5555".into());
    let html = HTML.replace("{{ENDPOINT}}", &endpoint);

    let event_loop = EventLoop::new();

    // macOS requires a native menu bar for Cmd+C/V/X/A/Z to work in WebView
    let menu = Menu::new();
    let edit_menu = Submenu::new("Edit", true);
    edit_menu.append(&PredefinedMenuItem::undo(None)).unwrap();
    edit_menu.append(&PredefinedMenuItem::redo(None)).unwrap();
    edit_menu.append(&PredefinedMenuItem::separator()).unwrap();
    edit_menu.append(&PredefinedMenuItem::cut(None)).unwrap();
    edit_menu.append(&PredefinedMenuItem::copy(None)).unwrap();
    edit_menu.append(&PredefinedMenuItem::paste(None)).unwrap();
    edit_menu.append(&PredefinedMenuItem::select_all(None)).unwrap();
    menu.append(&edit_menu).unwrap();

    // On macOS, initialize the menu to the NSApp
    #[cfg(target_os = "macos")]
    menu.init_for_nsapp();

    let window = WindowBuilder::new()
        .with_title("Chat Client")
        .with_inner_size(tao::dpi::LogicalSize::new(760.0, 600.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(400.0, 300.0))
        .build(&event_loop)
        .expect("Failed to create window");

    let _webview = WebViewBuilder::new()
        .with_html(&html)
        .with_focused(true)
        .build(&window)
        .expect("Failed to create webview");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *control_flow = ControlFlow::Exit;
        }
    });
}
