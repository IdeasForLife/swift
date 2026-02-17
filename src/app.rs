// Application UI Module / 应用 UI 模块
// Main user interface components using Dioxus framework / 使用 Dioxus 框架的主要 UI 组件
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use futures_util::stream::StreamExt;
use std::path::PathBuf;

// ===== History Module / 历史记录模块 =====

/// History entry structure / 历史记录条目结构
/// Stores complete information about a single HTTP request / 存储单个 HTTP 请求的完整信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,                    // Unique ID / 唯一标识符
    pub timestamp: u64,                // Unix timestamp / Unix 时间戳
    pub method: HttpMethod,            // HTTP method / HTTP 方法
    pub url: String,                   // Request URL / 请求地址
    pub headers: Vec<Header>,          // Request headers / 请求头
    pub body_type: BodyType,           // Body type / 请求体类型
    pub body_content: String,          // Body content (text-based) / 请求体内容（文本类型）
    pub form_fields: Vec<FormField>,   // Form fields / 表单字段
    pub raw_content_type: RawContentType, // Raw content type / 原始内容类型
}

impl HistoryEntry {
    /// Create a new history entry from request data / 从请求数据创建新的历史记录条目
    pub fn new(req: RequestData) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            method: req.method,
            url: req.url,
            headers: req.headers,
            body_type: req.body_type,
            body_content: req.body_content,
            form_fields: req.form_fields,
            raw_content_type: req.raw_content_type,
        }
    }

    /// Get display URL (truncated if too long) / 获取显示 URL（过长时截断）
    pub fn display_url(&self, max_len: usize) -> String {
        if self.url.len() > max_len {
            format!("{}...", &self.url[..max_len.saturating_sub(3)])
        } else {
            self.url.clone()
        }
    }
}

/// History manager / 历史记录管理器
/// Handles loading and saving history to disk / 处理历史记录的磁盘加载和保存
#[derive(Clone)]
pub struct HistoryManager {
    file_path: PathBuf,
}

impl HistoryManager {
    /// Create a new history manager / 创建新的历史记录管理器
    pub fn new() -> Self {
        // Get user's home directory / 获取用户主目录
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let history_dir = home.join(".swift");

        // Create directory if it doesn't exist / 如果目录不存在则创建
        std::fs::create_dir_all(&history_dir).ok();

        Self {
            file_path: history_dir.join("history.json"),
        }
    }

    /// Load history from file / 从文件加载历史记录
    pub fn load_history(&self) -> Vec<HistoryEntry> {
        if !self.file_path.exists() {
            return Vec::new();
        }

        match std::fs::read_to_string(&self.file_path) {
            Ok(content) => {
                serde_json::from_str(&content).unwrap_or_default()
            }
            Err(_) => Vec::new(),
        }
    }

    /// Save history to file / 保存历史记录到文件
    pub fn save_history(&self, history: &[HistoryEntry]) {
        if let Ok(content) = serde_json::to_string_pretty(history) {
            std::fs::write(&self.file_path, content).ok();
        }
    }
}

impl Default for HistoryManager {
    fn default() -> Self {
        Self::new()
    }
}

// ===== Main App Component / 主应用组件 =====

/// Main application component / 主应用组件
/// Contains all UI elements and state management for the HTTP tester / 包含 HTTP 测试工具的所有 UI 元素和状态管理
pub fn App() -> Element {
    // ===== State Signals / 状态信号 =====
    // URL input state / URL 输入状态
    let mut url = use_signal(|| String::from("https://httpbin.org/get"));

    // HTTP method dropdown state / HTTP 方法下拉框状态
    let mut method = use_signal(|| HttpMethod::Get);

    // Custom headers state / 自定义请求头状态
    let mut headers = use_signal(|| vec![Header { key: String::new(), value: String::new() }]);

    // Body type selector state / 请求体类型选择器状态
    let mut body_type = use_signal(|| BodyType::None);

    // Body content text state / 请求体内容文本状态
    let mut body_content = use_signal(|| String::new());

    // Form fields for FormUrlEncoded and FormData / 表单字段（用于 FormUrlEncoded 和 FormData）
    let mut form_fields = use_signal(|| vec![FormField { key: String::new(), value: String::new(), field_type: FormFieldType::Text }]);

    // Binary file path for Binary body type / 二进制文件路径（用于 Binary 请求体类型）
    let mut binary_file_path = use_signal(|| Option::<String>::None);

    // Raw content type selector / 原始内容类型选择器
    let mut raw_content_type = use_signal(|| RawContentType::TextPlain);

    // Response data state / 响应数据状态
    let mut response = use_signal(|| Option::<ResponseData>::None);

    // Loading state during request / 请求期间的加载状态
    let mut is_loading = use_signal(|| false);

    // Error message state / 错误消息状态
    let mut error_msg = use_signal(|| Option::<String>::None);

    // Method dropdown open/close state / 方法下拉框打开/关闭状态
    let mut dropdown_open = use_signal(|| false);

    // JSON format error message / JSON 格式化错误消息
    let mut json_format_error = use_signal(|| Option::<String>::None);

    // ===== History State / 历史记录状态 =====
    // History entries / 历史记录条目
    let mut history = use_signal(|| Vec::<HistoryEntry>::new());

    // History panel visibility / 历史记录面板可见性
    let mut history_visible = use_signal(|| false);

    // History search query / 历史记录搜索查询
    let mut history_search = use_signal(|| String::new());

    // History manager / 历史记录管理器
    let history_manager = HistoryManager::new();

    // Load history on startup / 启动时加载历史记录
    {
        let mut history = history.clone();
        let hm = history_manager.clone();
        use_effect(move || {
            let loaded = hm.load_history();
            // Keep only the most recent 100 entries / 只保留最近的 100 条记录
            let recent: Vec<_> = loaded.into_iter().rev().take(100).collect();
            history.set(recent);
        });
    }

    // ===== Async Request Handler / 异步请求处理器 =====
    // Use coroutine to handle async HTTP requests / 使用协程处理异步 HTTP 请求
    let send_tx = use_coroutine(|mut rx: UnboundedReceiver<RequestData>| async move {
        while let Some(req) = rx.next().await {
            // Send request and handle response / 发送请求并处理响应
            match crate::http_client::send_request(req.clone()).await {
                Ok(r) => {
                    response.set(Some(r));
                    is_loading.set(false);
                }
                Err(e) => {
                    error_msg.set(Some(e));
                    is_loading.set(false);
                }
            }
        }
    });

    // ===== Send Request Handler / 发送请求处理器 =====
    let send_req = {
        let hm = history_manager.clone();
        move |_| {
            // Set loading state and clear errors / 设置加载状态并清除错误
            is_loading.set(true);
            error_msg.set(None);

            // Build request data from current state / 从当前状态构建请求数据
            let req = RequestData {
                method: *method.read(),
                url: url.read().clone(),
                headers: headers.read().clone(),
                body_type: *body_type.read(),
                body_content: body_content.read().clone(),
                form_fields: form_fields.read().clone(),
                binary_file_path: binary_file_path.read().clone(),
                raw_content_type: *raw_content_type.read(),
            };

            // Save to history / 保存到历史记录
            let entry = HistoryEntry::new(req.clone());
            let mut current_history = history.read().clone();
            current_history.insert(0, entry);
            // Keep only 100 most recent / 只保留最近 100 条
            if current_history.len() > 100 {
                current_history.truncate(100);
            }
            history.set(current_history.clone());
            hm.save_history(&current_history);

            // Send request through coroutine / 通过协程发送请求
            send_tx.send(req);
        }
    };

    // ===== Load History Entry Handler / 加载历史记录条目处理器 =====
    let mut load_history_entry = {
        let mut url = url.clone();
        let mut method = method.clone();
        let mut headers = headers.clone();
        let mut body_type = body_type.clone();
        let mut body_content = body_content.clone();
        let mut form_fields = form_fields.clone();
        let mut raw_content_type = raw_content_type.clone();

        move |entry: HistoryEntry| {
            url.set(entry.url.clone());
            method.set(entry.method);
            headers.set(entry.headers.clone());
            body_type.set(entry.body_type);
            body_content.set(entry.body_content.clone());
            form_fields.set(entry.form_fields.clone());
            raw_content_type.set(entry.raw_content_type);
            history_visible.set(false);
        }
    };

    // ===== Method Button Color / 方法按钮颜色 =====
    let current_color = match *method.read() {
        HttpMethod::Get => "#22c55e",     // Green / 绿色
        HttpMethod::Post => "#f97316",    // Orange / 橙色
        HttpMethod::Put => "#3b82f6",     // Blue / 蓝色
        HttpMethod::Delete => "#ef4444",  // Red / 红色
        _ => "#6b7280",                   // Gray / 灰色
    };

    // ===== Filtered History / 过滤后的历史记录 =====
    let filtered_history = {
        let history = history.read();
        let search = history_search.read().to_lowercase();

        if search.is_empty() {
            history.clone()
        } else {
            history
                .iter()
                .filter(|entry| {
                    // Fuzzy search: match URL or method / 模糊搜索：匹配 URL 或方法
                    entry.url.to_lowercase().contains(&search)
                        || entry.method.as_str().to_lowercase().contains(&search)
                })
                .cloned()
                .collect()
        }
    };

    // ===== UI Rendering / UI 渲染 =====
    rsx! {
        // Main container / 主容器
        div { style: "display: flex; flex-direction: column; height: 100vh; background: #1a1a1a; font-family: sans-serif;",

            // ===== Header / 头部 =====
            div { style: "background: #2a2a2a; padding: 16px; border-bottom: 1px solid #333; display: flex; align-items: center; gap: 12px;",
                div { style: "width: 32px; height: 32px; background: #f97316; border-radius: 6px; display: flex; align-items: center; justify-content: center;", "⚡" }
                h1 { style: "margin: 0; color: #e5e5e5; font-size: 20px;", "Swift" }

                // Spacer / 间隔
                div { style: "flex: 1;" }

                // History Button / 历史记录按钮
                button {
                    style: "padding: 8px 16px; background: #333; color: #e5e5e5; border: 1px solid #444; border-radius: 6px; cursor: pointer; display: flex; align-items: center; gap: 8px;",
                    onclick: move |_| {
                        let current = *history_visible.read();
                        history_visible.set(!current);
                    },
                    "📜 History"
                    span { style: "font-size: 12px; background: #f97316; padding: 2px 6px; border-radius: 4px;", "{history.read().len()}" }
                }
            }

            // ===== Content Area / 内容区域 =====
            // Split into Request (top) and Response (bottom) panels / 分为请求（上）和响应（下）面板
            div { style: "flex: 1; display: grid; grid-template-rows: 1fr 1fr; gap: 16px; padding: 16px; overflow: hidden;",

                // ===== Request Panel / 请求面板 =====
                div { style: "background: #2a2a2a; border: 1px solid #333; border-radius: 8px; display: flex; flex-direction: column; overflow: hidden;",
                    div { style: "padding: 12px 16px; border-bottom: 1px solid #333; color: #a3a3a3; font-size: 14px; font-weight: bold;", "REQUEST" }

                    div { style: "padding: 16px; overflow: auto;",

                        // ===== URL Bar / URL 栏 =====
                        div { style: "display: flex; gap: 8px; margin-bottom: 16px;",
                            div { style: "position: relative;",
                                // HTTP Method Dropdown Button / HTTP 方法下拉按钮
                                button {
                                    style: "padding: 8px 16px; color: white; border: none; border-radius: 6px; font-weight: bold; cursor: pointer;",
                                    background: "{current_color}",
                                    onclick: move |_| dropdown_open.set(!dropdown_open()),
                                    {method.read().as_str()}
                                    span { style: "font-size: 10px; margin-left: 4px;", "▼" }
                                }
                                // Method Dropdown Menu / 方法下拉菜单
                                if *dropdown_open.read() {
                                    div {
                                        style: "position: absolute; top: 100%; left: 0; margin-top: 4px; background: #333; border: 1px solid #444; border-radius: 6px; z-index: 100; min-width: 100px;",
                                        button {
                                            style: "width: 100%; padding: 8px; text-align: left; color: #e5e5e5; background: transparent; border: none; cursor: pointer;",
                                            onclick: move |_| {
                                                method.set(HttpMethod::Get);
                                                dropdown_open.set(false);
                                            },
                                            "GET"
                                        }
                                        button {
                                            style: "width: 100%; padding: 8px; text-align: left; color: #e5e5e5; background: transparent; border: none; cursor: pointer;",
                                            onclick: move |_| {
                                                method.set(HttpMethod::Post);
                                                dropdown_open.set(false);
                                            },
                                            "POST"
                                        }
                                        button {
                                            style: "width: 100%; padding: 8px; text-align: left; color: #e5e5e5; background: transparent; border: none; cursor: pointer;",
                                            onclick: move |_| {
                                                method.set(HttpMethod::Put);
                                                dropdown_open.set(false);
                                            },
                                            "PUT"
                                        }
                                        button {
                                            style: "width: 100%; padding: 8px; text-align: left; color: #e5e5e5; background: transparent; border: none; cursor: pointer;",
                                            onclick: move |_| {
                                                method.set(HttpMethod::Delete);
                                                dropdown_open.set(false);
                                            },
                                            "DELETE"
                                        }
                                        button {
                                            style: "width: 100%; padding: 8px; text-align: left; color: #e5e5e5; background: transparent; border: none; cursor: pointer;",
                                            onclick: move |_| {
                                                method.set(HttpMethod::Patch);
                                                dropdown_open.set(false);
                                            },
                                            "PATCH"
                                        }
                                        button {
                                            style: "width: 100%; padding: 8px; text-align: left; color: #e5e5e5; background: transparent; border: none; cursor: pointer;",
                                            onclick: move |_| {
                                                method.set(HttpMethod::Head);
                                                dropdown_open.set(false);
                                            },
                                            "HEAD"
                                        }
                                        button {
                                            style: "width: 100%; padding: 8px; text-align: left; color: #e5e5e5; background: transparent; border: none; cursor: pointer;",
                                            onclick: move |_| {
                                                method.set(HttpMethod::Options);
                                                dropdown_open.set(false);
                                            },
                                            "OPTIONS"
                                        }
                                    }
                                }
                            }

                            // URL Input Field / URL 输入框
                            input {
                                style: "flex: 1; padding: 10px 12px; background: #333; border: 1px solid #444; border-radius: 6px; color: #e5e5e5;",
                                value: "{url}",
                                oninput: move |evt: Event<FormData>| url.set(evt.value())
                            }

                            // Send Button / 发送按钮
                            button {
                                style: "padding: 10px 24px; background: #f97316; color: white; border: none; border-radius: 6px; font-weight: bold; cursor: pointer;",
                                disabled: *is_loading.read(),
                                onclick: send_req,
                                {if *is_loading.read() { "Sending..." } else { "Send" }}
                            }
                        }

                        // ===== Headers Section / 请求头部分 =====
                        div { style: "margin-bottom: 16px;",
                            div { style: "display: flex; justify-content: space-between; margin-bottom: 8px;",
                                span { style: "font-weight: bold; color: #e5e5e5;", "Headers" }
                                button {
                                    style: "padding: 4px 12px; background: #333; color: #a3a3a3; border: 1px solid #444; border-radius: 4px; cursor: pointer;",
                                    onclick: move |_| {
                                        let mut h = headers.read().clone();
                                        h.push(Header { key: String::new(), value: String::new() });
                                        headers.set(h);
                                    },
                                    "+ Add"
                                }
                            }
                            // Header Key-Value List / 请求头键值对列表
                            {
                                headers.read().iter().enumerate().map(|(i, h)| {
                                    rsx! {
                                        div { style: "display: flex; gap: 8px; margin-bottom: 8px;",
                                            input {
                                                style: "flex: 1; padding: 8px; background: #333; border: 1px solid #444; border-radius: 4px; color: #e5e5e5;",
                                                placeholder: "Key",
                                                value: "{h.key}",
                                                oninput: move |evt: Event<FormData>| {
                                                    let mut h2 = headers.read().clone();
                                                    h2[i].key = evt.value();
                                                    headers.set(h2);
                                                }
                                            }
                                            input {
                                                style: "flex: 1; padding: 8px; background: #333; border: 1px solid #444; border-radius: 4px; color: #e5e5e5;",
                                                placeholder: "Value",
                                                value: "{h.value}",
                                                oninput: move |evt: Event<FormData>| {
                                                    let mut h2 = headers.read().clone();
                                                    h2[i].value = evt.value();
                                                    headers.set(h2);
                                                }
                                            }
                                            button {
                                                style: "width: 32px; background: #333; color: #ef4444; border: 1px solid #444; border-radius: 4px; cursor: pointer;",
                                                onclick: move |_| {
                                                    let mut h2 = headers.read().clone();
                                                    h2.remove(i);
                                                    if h2.is_empty() {
                                                        h2.push(Header { key: String::new(), value: String::new() });
                                                    }
                                                    headers.set(h2);
                                                },
                                                "×"
                                            }
                                        }
                                    }
                                })
                            }
                        }

                        // ===== Body Section / 请求体部分 =====
                        div {
                            div { style: "display: flex; justify-content: space-between; margin-bottom: 8px;",
                                span { style: "font-weight: bold; color: #e5e5e5;", "Body" }
                                // Body Type Selector / 请求体类型选择器
                                select {
                                    style: "padding: 4px 12px; background: #333; color: #e5e5e5; border: 1px solid #444; border-radius: 4px;",
                                    value: match &*body_type.read() {
                                        BodyType::None => "none",
                                        BodyType::Json => "json",
                                        BodyType::Text => "text",
                                        BodyType::FormData => "formdata",
                                        BodyType::FormUrlEncoded => "formurlencoded",
                                        BodyType::Binary => "binary",
                                        BodyType::Raw => "raw",
                                    }.to_string(),
                                    onchange: move |evt: Event<FormData>| {
                                        let bt = match evt.value().as_str() {
                                            "json" => BodyType::Json,
                                            "text" => BodyType::Text,
                                            "formdata" => BodyType::FormData,
                                            "formurlencoded" => BodyType::FormUrlEncoded,
                                            "binary" => BodyType::Binary,
                                            "raw" => BodyType::Raw,
                                            _ => BodyType::None,
                                        };
                                        body_type.set(bt);
                                    },
                                    option { value: "none", "None" }
                                    option { value: "json", "JSON" }
                                    option { value: "text", "Text" }
                                    option { value: "formdata", "Form Data" }
                                    option { value: "formurlencoded", "x-www-form-urlencoded" }
                                    option { value: "binary", "Binary" }
                                    option { value: "raw", "Raw" }
                                }
                            }

                            // ===== Body Content Based on Type / 根据类型显示请求体内容 =====
                            {
                                match &*body_type.read() {
                                    // No Body / 无请求体
                                    BodyType::None => rsx! {
                                        div { style: "padding: 20px; text-align: center; color: #a3a3a3;", "No body" }
                                    },

                                    // JSON Body with Beautify/Minify buttons / JSON 请求体带格式化/压缩按钮
                                    BodyType::Json => rsx! {
                                        div {
                                            div { style: "display: flex; gap: 8px; margin-bottom: 8px; align-items: center;",
                                                button {
                                                    style: "padding: 4px 12px; background: #333; color: #22c55e; border: 1px solid #444; border-radius: 4px; cursor: pointer; font-size: 12px;",
                                                    onclick: move |_| {
                                                        json_format_error.set(None);
                                                        let content = body_content.read().clone();
                                                        match serde_json::from_str::<serde_json::Value>(&content) {
                                                            Ok(v) => {
                                                                body_content.set(serde_json::to_string_pretty(&v).unwrap_or_default());
                                                            }
                                                            Err(e) => {
                                                                json_format_error.set(Some(format!("Invalid JSON: {}", e)));
                                                            }
                                                        }
                                                    },
                                                    "Beautify"
                                                }
                                                button {
                                                    style: "padding: 4px 12px; background: #333; color: #f97316; border: 1px solid #444; border-radius: 4px; cursor: pointer; font-size: 12px;",
                                                    onclick: move |_| {
                                                        json_format_error.set(None);
                                                        let content = body_content.read().clone();
                                                        match serde_json::from_str::<serde_json::Value>(&content) {
                                                            Ok(v) => {
                                                                body_content.set(serde_json::to_string(&v).unwrap_or_default());
                                                            }
                                                            Err(e) => {
                                                                json_format_error.set(Some(format!("Invalid JSON: {}", e)));
                                                            }
                                                        }
                                                    },
                                                    "Minify"
                                                }
                                                if let Some(err) = json_format_error.read().as_ref() {
                                                    span { style: "color: #ef4444; font-size: 12px;", "{err}" }
                                                }
                                            }
                                            textarea {
                                                style: "width: 100%; min-height: 100px; max-height: 400px; padding: 12px; background: #333; border: 1px solid #444; border-radius: 6px; color: #e5e5e5; font-family: monospace; resize: vertical; overflow: auto;",
                                                placeholder: r#"{{"key": "value"}}"#,
                                                value: "{body_content}",
                                                oninput: move |evt: Event<FormData>| {
                                                    body_content.set(evt.value());
                                                    json_format_error.set(None);
                                                }
                                            }
                                        }
                                    },

                                    // Plain Text Body / 纯文本请求体
                                    BodyType::Text => rsx! {
                                        textarea {
                                            style: "width: 100%; min-height: 100px; max-height: 400px; padding: 12px; background: #333; border: 1px solid #444; border-radius: 6px; color: #e5e5e5; font-family: monospace; resize: vertical; overflow: auto;",
                                            value: "{body_content}",
                                            oninput: move |evt: Event<FormData>| body_content.set(evt.value())
                                        }
                                    },

                                    // Form URL Encoded - Key-Value pairs / 表单 URL 编码 - 键值对
                                    BodyType::FormUrlEncoded => rsx! {
                                        div {
                                            div { style: "display: flex; justify-content: space-between; margin-bottom: 8px;",
                                                span { style: "font-size: 12px; color: #a3a3a3;", "Key-Value pairs" }
                                                button {
                                                    style: "padding: 4px 12px; background: #333; color: #a3a3a3; border: 1px solid #444; border-radius: 4px; cursor: pointer; font-size: 12px;",
                                                    onclick: move |_| {
                                                        let mut fields = form_fields.read().clone();
                                                        fields.push(FormField { key: String::new(), value: String::new(), field_type: FormFieldType::Text });
                                                        form_fields.set(fields);
                                                    },
                                                    "+ Add Field"
                                                }
                                            }
                                            {
                                                form_fields.read().iter().enumerate().map(|(i, field)| {
                                                    rsx! {
                                                        div { style: "display: flex; gap: 8px; margin-bottom: 8px; align-items: center;",
                                                            input {
                                                                style: "flex: 1; padding: 8px; background: #333; border: 1px solid #444; border-radius: 4px; color: #e5e5e5;",
                                                                placeholder: "Key",
                                                                value: "{field.key}",
                                                                oninput: move |evt: Event<FormData>| {
                                                                    let mut fields = form_fields.read().clone();
                                                                    fields[i].key = evt.value();
                                                                    form_fields.set(fields);
                                                                }
                                                            }
                                                            input {
                                                                style: "flex: 1; padding: 8px; background: #333; border: 1px solid #444; border-radius: 4px; color: #e5e5e5;",
                                                                placeholder: "Value",
                                                                value: "{field.value}",
                                                                oninput: move |evt: Event<FormData>| {
                                                                    let mut fields = form_fields.read().clone();
                                                                    fields[i].value = evt.value();
                                                                    form_fields.set(fields);
                                                                }
                                                            }
                                                            button {
                                                                style: "width: 32px; background: #333; color: #ef4444; border: 1px solid #444; border-radius: 4px; cursor: pointer;",
                                                                onclick: move |_| {
                                                                    let mut fields = form_fields.read().clone();
                                                                    fields.remove(i);
                                                                    if fields.is_empty() {
                                                                        fields.push(FormField { key: String::new(), value: String::new(), field_type: FormFieldType::Text });
                                                                    }
                                                                    form_fields.set(fields);
                                                                },
                                                                "×"
                                                            }
                                                        }
                                                    }
                                                })
                                            }
                                        }
                                    },

                                    // Form Data (Multipart) - Text or File fields / 表单数据（多部分）- 文本或文件字段
                                    BodyType::FormData => rsx! {
                                        div {
                                            div { style: "display: flex; justify-content: space-between; margin-bottom: 8px;",
                                                span { style: "font-size: 12px; color: #a3a3a3;", "Key-Value pairs (Text or File)" }
                                                button {
                                                    style: "padding: 4px 12px; background: #333; color: #a3a3a3; border: 1px solid #444; border-radius: 4px; cursor: pointer; font-size: 12px;",
                                                    onclick: move |_| {
                                                        let mut fields = form_fields.read().clone();
                                                        fields.push(FormField { key: String::new(), value: String::new(), field_type: FormFieldType::Text });
                                                        form_fields.set(fields);
                                                    },
                                                    "+ Add Field"
                                                }
                                            }
                                            {
                                                form_fields.read().iter().enumerate().map(|(i, field)| {
                                                    rsx! {
                                                        div { style: "display: flex; gap: 8px; margin-bottom: 8px; align-items: center;",
                                                            input {
                                                                style: "flex: 1; padding: 8px; background: #333; border: 1px solid #444; border-radius: 4px; color: #e5e5e5;",
                                                                placeholder: "Key",
                                                                value: "{field.key}",
                                                                oninput: move |evt: Event<FormData>| {
                                                                    let mut fields = form_fields.read().clone();
                                                                    fields[i].key = evt.value();
                                                                    form_fields.set(fields);
                                                                }
                                                            }
                                                            // Value input or file path / 值输入框或文件路径
                                                            if field.field_type == FormFieldType::Text {
                                                                input {
                                                                    style: "flex: 1; padding: 8px; background: #333; border: 1px solid #444; border-radius: 4px; color: #e5e5e5;",
                                                                    placeholder: "Value",
                                                                    value: "{field.value}",
                                                                    oninput: move |evt: Event<FormData>| {
                                                                        let mut fields = form_fields.read().clone();
                                                                        fields[i].value = evt.value();
                                                                        form_fields.set(fields);
                                                                    }
                                                                }
                                                            } else {
                                                                input {
                                                                    style: "flex: 1; padding: 8px; background: #333; border: 1px solid #444; border-radius: 4px; color: #a3a3a3;",
                                                                    placeholder: "File path",
                                                                    value: "{field.value}",
                                                                    oninput: move |evt: Event<FormData>| {
                                                                        let mut fields = form_fields.read().clone();
                                                                        fields[i].value = evt.value();
                                                                        form_fields.set(fields);
                                                                    }
                                                                }
                                                            }
                                                            // Toggle between Text and File / 切换文本和文件
                                                            button {
                                                                style: "padding: 4px 12px; background: #444; color: #e5e5e5; border: 1px solid #555; border-radius: 4px; cursor: pointer; font-size: 12px;",
                                                                onclick: move |_| {
                                                                    let mut fields = form_fields.read().clone();
                                                                    fields[i].field_type = if fields[i].field_type == FormFieldType::Text {
                                                                        FormFieldType::File
                                                                    } else {
                                                                        FormFieldType::Text
                                                                    };
                                                                    form_fields.set(fields);
                                                                },
                                                                {if field.field_type == FormFieldType::Text { "File" } else { "Text" }}
                                                            }
                                                            button {
                                                                style: "width: 32px; background: #333; color: #ef4444; border: 1px solid #444; border-radius: 4px; cursor: pointer;",
                                                                onclick: move |_| {
                                                                    let mut fields = form_fields.read().clone();
                                                                    fields.remove(i);
                                                                    if fields.is_empty() {
                                                                        fields.push(FormField { key: String::new(), value: String::new(), field_type: FormFieldType::Text });
                                                                    }
                                                                    form_fields.set(fields);
                                                                },
                                                                "×"
                                                            }
                                                        }
                                                    }
                                                })
                                            }
                                        }
                                    },

                                    // Binary File Upload / 二进制文件上传
                                    BodyType::Binary => rsx! {
                                        div {
                                            div { style: "display: flex; gap: 8px; align-items: center;",
                                                input {
                                                    style: "flex: 1; padding: 8px; background: #333; border: 1px solid #444; border-radius: 4px; color: #e5e5e5;",
                                                    placeholder: "File path",
                                                    value: "{binary_file_path.read().as_ref().unwrap_or(&String::new())}",
                                                    oninput: move |evt: Event<FormData>| {
                                                        binary_file_path.set(Some(evt.value()));
                                                    }
                                                }
                                                span { style: "font-size: 12px; color: #a3a3a3;", "(Max 100MB)" }
                                            }
                                        }
                                    },

                                    // Raw Content with Content-Type selector / 带内容类型选择器的原始内容
                                    BodyType::Raw => rsx! {
                                        div {
                                            div { style: "display: flex; justify-content: space-between; align-items: center; margin-bottom: 8px;",
                                                // Content-Type Selector / 内容类型选择器
                                                select {
                                                    style: "padding: 4px 12px; background: #333; color: #e5e5e5; border: 1px solid #444; border-radius: 4px;",
                                                    value: match &*raw_content_type.read() {
                                                        RawContentType::TextPlain => "text",
                                                        RawContentType::ApplicationJson => "json",
                                                        RawContentType::ApplicationXml => "xml",
                                                        RawContentType::TextHtml => "html",
                                                        RawContentType::TextXml => "textxml",
                                                    }.to_string(),
                                                    onchange: move |evt: Event<FormData>| {
                                                        if let Some(ct) = RawContentType::from_str(&evt.value()) {
                                                            raw_content_type.set(ct);
                                                        }
                                                    },
                                                    option { value: "text", "Text/plain" }
                                                    option { value: "json", "Application/JSON" }
                                                    option { value: "xml", "Application/XML" }
                                                    option { value: "html", "Text/HTML" }
                                                    option { value: "textxml", "Text/XML" }
                                                }
                                                div { style: "display: flex; gap: 8px; align-items: center;",
                                                    button {
                                                        style: "padding: 4px 12px; background: #333; color: #22c55e; border: 1px solid #444; border-radius: 4px; cursor: pointer; font-size: 12px;",
                                                        onclick: move |_| {
                                                            json_format_error.set(None);
                                                            let content = body_content.read().clone();
                                                            match serde_json::from_str::<serde_json::Value>(&content) {
                                                                Ok(v) => {
                                                                    body_content.set(serde_json::to_string_pretty(&v).unwrap_or_default());
                                                                }
                                                                Err(e) => {
                                                                    json_format_error.set(Some(format!("Invalid JSON: {}", e)));
                                                                }
                                                            }
                                                        },
                                                        "Beautify"
                                                    }
                                                    button {
                                                        style: "padding: 4px 12px; background: #333; color: #f97316; border: 1px solid #444; border-radius: 4px; cursor: pointer; font-size: 12px;",
                                                        onclick: move |_| {
                                                            json_format_error.set(None);
                                                            let content = body_content.read().clone();
                                                            match serde_json::from_str::<serde_json::Value>(&content) {
                                                                Ok(v) => {
                                                                    body_content.set(serde_json::to_string(&v).unwrap_or_default());
                                                                }
                                                                Err(e) => {
                                                                    json_format_error.set(Some(format!("Invalid JSON: {}", e)));
                                                                }
                                                            }
                                                        },
                                                        "Minify"
                                                    }
                                                    if let Some(err) = json_format_error.read().as_ref() {
                                                        span { style: "color: #ef4444; font-size: 12px;", "{err}" }
                                                    }
                                                }
                                            }
                                            textarea {
                                                style: "width: 100%; min-height: 100px; max-height: 400px; padding: 12px; background: #333; border: 1px solid #444; border-radius: 6px; color: #e5e5e5; font-family: monospace; resize: vertical; overflow: auto;",
                                                placeholder: "Raw content",
                                                value: "{body_content}",
                                                oninput: move |evt: Event<FormData>| {
                                                    body_content.set(evt.value());
                                                    json_format_error.set(None);
                                                }
                                            }
                                        }
                                    },
                                }
                            }
                        }

                        // ===== Error Display / 错误显示 =====
                        if let Some(e) = error_msg.read().as_ref() {
                            div { style: "margin-top: 16px; padding: 12px; background: #ef4444; border-radius: 6px; color: white;",
                                {e.clone()}
                            }
                        }
                    }
                }

                // ===== Response Panel / 响应面板 =====
                div { style: "background: #2a2a2a; border: 1px solid #333; border-radius: 8px; display: flex; flex-direction: column; overflow: hidden; min-height: 200px; resize: vertical;",
                    div { style: "padding: 12px 16px; border-bottom: 1px solid #333; color: #a3a3a3; font-size: 14px; font-weight: bold; display: flex; align-items: center;",
                        "RESPONSE "
                        // Status and Duration Display / 状态和耗时显示
                        {
                            match &*response.read() {
                                Some(r) => {
                                    let status_color = if r.status >= 200 && r.status < 300 { "#22c55e" } else { "#ef4444" };
                                    rsx! {
                                        span {
                                            style: "margin-left: 16px;",
                                            color: "{status_color}",
                                            "{r.status} {r.duration_ms}ms"
                                        }
                                    }
                                }
                                None => rsx! { "" }
                            }
                        }
                    }

                    div { style: "flex: 1; overflow: auto; padding: 16px;",
                        // Loading Indicator / 加载指示器
                        if *is_loading.read() {
                            div { style: "display: flex; align-items: center; justify-content: center; height: 100%; color: #a3a3a3;",
                                "Loading..."
                            }
                        // Response Body Display / 响应体显示
                        } else if let Some(ref r) = *response.read() {
                            pre {
                                style: "margin: 0; color: #e5e5e5; font-family: monospace; white-space: pre-wrap; word-break: break-word;",
                                {format_json(&r.body)}
                            }
                        // Empty State / 空状态
                        } else {
                            div { style: "display: flex; align-items: center; justify-content: center; height: 100%; color: #a3a3a3;",
                                "Send a request to see response"
                            }
                        }
                    }
                }
            }
        }

        // ===== History Sidebar / 历史记录侧边栏 =====
        if *history_visible.read() {
            div { style: "position: fixed; top: 64px; left: 0; width: 400px; height: calc(100vh - 64px); background: #2a2a2a; border-right: 1px solid #333; display: flex; flex-direction: column; z-index: 50;",
                // History Header / 历史记录头部
                div { style: "padding: 16px; border-bottom: 1px solid #333;",
                    div { style: "display: flex; justify-content: space-between; align-items: center; margin-bottom: 12px;",
                        h2 { style: "margin: 0; color: #e5e5e5; font-size: 16px;", "📜 History" }
                        button {
                            style: "padding: 4px 12px; background: #333; color: #e5e5e5; border: 1px solid #444; border-radius: 4px; cursor: pointer;",
                            onclick: move |_| history_visible.set(false),
                            "×"
                        }
                    }
                    // Search Box / 搜索框
                    input {
                        style: "width: 100%; padding: 8px 12px; background: #333; border: 1px solid #444; border-radius: 4px; color: #e5e5e5;",
                        placeholder: "Search URL or method...",
                        value: "{history_search}",
                        oninput: move |evt: Event<FormData>| history_search.set(evt.value())
                    }
                }

                // History List / 历史记录列表
                div { style: "flex: 1; overflow-y: auto; padding: 8px;",
                    if filtered_history.is_empty() {
                        div { style: "padding: 40px; text-align: center; color: #a3a3a3;",
                            "No history found"
                        }
                    } else {
                        {
                            filtered_history.iter().map(|entry| {
                                let entry_clone = entry.clone();
                                let method_color = match entry.method {
                                    HttpMethod::Get => "#22c55e",
                                    HttpMethod::Post => "#f97316",
                                    HttpMethod::Put => "#3b82f6",
                                    HttpMethod::Delete => "#ef4444",
                                    _ => "#6b7280",
                                };
                                rsx! {
                                    div {
                                        key: "{entry.id}",
                                        style: "padding: 12px; margin-bottom: 8px; background: #333; border-radius: 6px; cursor: pointer; border: 1px solid transparent;",
                                        onmouseover: move |_| {},
                                        onmouseout: move |_| {},
                                        onclick: move |_| load_history_entry(entry_clone.clone()),
                                        div { style: "display: flex; align-items: center; gap: 8px; margin-bottom: 4px;",
                                            span {
                                                style: "padding: 2px 6px; background: {method_color}; color: white; border-radius: 4px; font-size: 11px; font-weight: bold;",
                                                "{entry.method.as_str()}"
                                            }
                                            span { style: "flex: 1; color: #e5e5e5; font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;",
                                                "{entry.display_url(60)}"
                                            }
                                        }
                                        div { style: "font-size: 11px; color: #a3a3a3;",
                                            {format_timestamp(entry.timestamp)}
                                        }
                                    }
                                }
                            })
                        }
                    }
                }
            }
        }
    }
}

/// Format timestamp to human-readable string / 格式化时间戳为可读字符串
fn format_timestamp(timestamp: u64) -> String {
    use chrono::{DateTime, Local, Utc};
    let dt = DateTime::<Utc>::from_timestamp(timestamp as i64, 0)
        .unwrap_or_default()
        .with_timezone(&Local);
    dt.format("%Y-%m-%d %H:%M:%S").to_string()
}

/// Format JSON response body / 格式化 JSON 响应体
/// Attempts to parse and pretty-print JSON, returns original if invalid / 尝试解析并美化打印 JSON，如果无效则返回原始内容
fn format_json(body: &str) -> String {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
        serde_json::to_string_pretty(&v).unwrap_or(body.to_string())
    } else {
        body.to_string()
    }
}

// ===== Type Definitions / 类型定义 =====

/// HTTP Method Enum / HTTP 方法枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HttpMethod { Get, Post, Put, Delete, Patch, Head, Options }

impl HttpMethod {
    /// Convert HTTP method to string representation / 将 HTTP 方法转换为字符串表示
    pub fn as_str(&self) -> &'static str {
        match self {
            HttpMethod::Get => "GET",
            HttpMethod::Post => "POST",
            HttpMethod::Put => "PUT",
            HttpMethod::Delete => "DELETE",
            HttpMethod::Patch => "PATCH",
            HttpMethod::Head => "HEAD",
            HttpMethod::Options => "OPTIONS",
        }
    }
}

/// Request Body Type Enum / 请求体类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodyType {
    None,             // No body / 无请求体
    Json,             // JSON formatted body / JSON 格式请求体
    Text,             // Plain text body / 纯文本请求体
    FormData,         // Multipart form data / 多部分表单数据
    FormUrlEncoded,   // URL-encoded form data / URL 编码表单数据
    Binary,           // Binary file upload / 二进制文件上传
    Raw,              // Raw text with custom content-type / 带自定义内容类型的原始文本
}

/// Form Field Struct / 表单字段结构体
/// Represents a single field in form data / 表示表单数据中的单个字段
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FormField {
    pub key: String,                // Field name / 字段名
    pub value: String,              // Field value or file path / 字段值或文件路径
    pub field_type: FormFieldType,  // Field type (text or file) / 字段类型（文本或文件）
}

/// Form Field Type Enum / 表单字段类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FormFieldType {
    Text,    // Text field / 文本字段
    File,    // File upload field / 文件上传字段
}

/// Raw Content Type Enum / 原始内容类型枚举
/// For Raw body type, specifies the content-type header / 用于 Raw 请求体类型，指定 content-type 头
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RawContentType {
    TextPlain,         // text/plain
    ApplicationJson,   // application/json
    ApplicationXml,    // application/xml
    TextHtml,         // text/html
    TextXml,          // text/xml
}

impl RawContentType {
    /// Get content-type string value / 获取 content-type 字符串值
    pub fn as_str(&self) -> &'static str {
        match self {
            RawContentType::TextPlain => "text/plain",
            RawContentType::ApplicationJson => "application/json",
            RawContentType::ApplicationXml => "application/xml",
            RawContentType::TextHtml => "text/html",
            RawContentType::TextXml => "text/xml",
        }
    }

    /// Parse string to RawContentType / 将字符串解析为 RawContentType
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "text" => Some(RawContentType::TextPlain),
            "json" => Some(RawContentType::ApplicationJson),
            "xml" => Some(RawContentType::ApplicationXml),
            "html" => Some(RawContentType::TextHtml),
            "textxml" => Some(RawContentType::TextXml),
            _ => None,
        }
    }
}

/// HTTP Header Struct / HTTP 头部结构体
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Header {
    pub key: String,    // Header name / 头部名称
    pub value: String,  // Header value / 头部值
}

/// Request Data Struct / 请求数据结构体
/// Contains all information needed to make an HTTP request / 包含发起 HTTP 请求所需的所有信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestData {
    pub method: HttpMethod,              // HTTP method / HTTP 方法
    pub url: String,                     // Target URL / 目标 URL
    pub headers: Vec<Header>,            // Custom headers / 自定义请求头
    pub body_type: BodyType,             // Body type / 请求体类型
    pub body_content: String,            // Body content (for text-based types) / 请求体内容（用于文本类型）
    pub form_fields: Vec<FormField>,     // Form fields (for form data types) / 表单字段（用于表单数据类型）
    pub binary_file_path: Option<String>, // Binary file path / 二进制文件路径
    pub raw_content_type: RawContentType, // Raw content type / 原始内容类型
}

/// Response Data Struct / 响应数据结构体
/// Contains the HTTP response information / 包含 HTTP 响应信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseData {
    pub status: u16,            // HTTP status code / HTTP 状态码
    pub body: String,           // Response body / 响应体
    pub duration_ms: u64,       // Request duration in milliseconds / 请求耗时（毫秒）
    pub headers: Vec<Header>,   // Response headers / 响应头
}
