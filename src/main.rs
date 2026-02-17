// Swift API Testing Tool - Pure Rust Implementation
// Swift API 测试工具 - 纯 Rust 实现
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use dioxus::prelude::*;

// Application modules / 应用模块
mod app;
mod http_client;

/// Main entry point / 主入口函数
/// Launches the desktop application with the main App component / 启动桌面应用
fn main() {
    LaunchBuilder::desktop().launch(app::App);
}
