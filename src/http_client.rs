// HTTP Client Module / HTTP 客户端模块
// Handles sending HTTP requests and processing responses / 处理 HTTP 请求发送和响应处理

use crate::app::{RequestData, ResponseData, FormFieldType};
use std::time::Instant;

/// Sends an HTTP request and returns the response / 发送 HTTP 请求并返回响应
///
/// # Arguments / 参数
/// * `request` - Request data containing method, URL, headers, and body / 请求数据，包含方法、URL、头部和请求体
///
/// # Returns / 返回
/// * `Result<ResponseData, String>` - Response data or error message / 响应数据或错误信息
pub async fn send_request(request: RequestData) -> Result<ResponseData, String> {
    // Record start time for measuring request duration / 记录开始时间用于测量请求耗时
    let start = Instant::now();

    // Build HTTP client with redirect handling / 构建 HTTP 客户端并处理重定向
    // - Limited to 10 redirects to prevent infinite loops / 限制最多 10 次重定向防止无限循环
    // - 30 second timeout to prevent hanging / 30 秒超时防止挂起
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::limited(10))
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    // Create request builder based on HTTP method / 根据 HTTP 方法创建请求构建器
    let mut request_builder = match request.method {
        crate::app::HttpMethod::Get => client.request(reqwest::Method::GET, &request.url),
        crate::app::HttpMethod::Post => client.request(reqwest::Method::POST, &request.url),
        crate::app::HttpMethod::Put => client.request(reqwest::Method::PUT, &request.url),
        crate::app::HttpMethod::Delete => client.request(reqwest::Method::DELETE, &request.url),
        crate::app::HttpMethod::Patch => client.request(reqwest::Method::PATCH, &request.url),
        crate::app::HttpMethod::Head => client.request(reqwest::Method::HEAD, &request.url),
        crate::app::HttpMethod::Options => client.request(reqwest::Method::OPTIONS, &request.url),
    };

    // Add default User-Agent header / 添加默认 User-Agent 头
    request_builder = request_builder.header("User-Agent", "Swift-API-Tester/1.0");

    // Add custom headers / 添加自定义请求头
    // Skip empty keys or values to avoid invalid headers / 跳过空键或值避免无效头部
    for header in &request.headers {
        if !header.key.is_empty() && !header.value.is_empty() {
            request_builder = request_builder.header(&header.key, &header.value);
        }
    }

    // Add request body based on body type / 根据请求体类型添加请求体
    request_builder = match request.body_type {
        // JSON body - validates JSON before sending / JSON 请求体 - 发送前验证 JSON
        crate::app::BodyType::Json => {
            if !request.body_content.is_empty() {
                // Validate JSON format / 验证 JSON 格式
                if let Err(e) = serde_json::from_str::<serde_json::Value>(&request.body_content) {
                    return Err(format!("Invalid JSON: {}", e));
                }
                request_builder
                    .header("content-type", "application/json")
                    .body(request.body_content)
            } else {
                request_builder
            }
        }
        // Plain text body / 纯文本请求体
        crate::app::BodyType::Text => request_builder.body(request.body_content),

        // Form URL encoded - application/x-www-form-urlencoded / 表单 URL 编码
        crate::app::BodyType::FormUrlEncoded => {
            let mut form_params = std::collections::HashMap::new();
            for field in &request.form_fields {
                if !field.key.is_empty() {
                    form_params.insert(field.key.clone(), field.value.clone());
                }
            }
            request_builder.form(&form_params)
        }

        // Multipart form data - supports file uploads / 多部分表单数据 - 支持文件上传
        crate::app::BodyType::FormData => {
            let mut multipart_form = reqwest::multipart::Form::new();
            for field in &request.form_fields {
                if !field.key.is_empty() {
                    if field.field_type == FormFieldType::File {
                        // Handle file upload / 处理文件上传
                        if !field.value.is_empty() {
                            // Check if file exists and get its size / 检查文件是否存在并获取大小
                            let metadata = std::fs::metadata(&field.value)
                                .map_err(|e| format!("Cannot read file '{}': {}", field.value, e))?;
                            let file_size = metadata.len();

                            // Limit file size to 100MB to prevent memory issues / 限制文件大小为 100MB 防止内存问题
                            const MAX_FILE_SIZE: u64 = 100 * 1024 * 1024;
                            if file_size > MAX_FILE_SIZE {
                                return Err(format!("File '{}' is too large (max 100MB)", field.value));
                            }

                            // Extract filename from path / 从路径中提取文件名
                            let filename = std::path::Path::new(&field.value)
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("filename");

                            // Read file bytes / 读取文件字节
                            let bytes = std::fs::read(&field.value)
                                .map_err(|e| format!("Failed to read file '{}': {}", field.value, e))?;
                            let part = reqwest::multipart::Part::bytes(bytes)
                                .file_name(filename.to_string());
                            multipart_form = multipart_form.part(field.key.clone(), part);
                        }
                    } else {
                        // Handle text field / 处理文本字段
                        multipart_form = multipart_form.text(field.key.clone(), field.value.clone());
                    }
                }
            }
            request_builder.multipart(multipart_form)
        }

        // Binary file upload / 二进制文件上传
        crate::app::BodyType::Binary => {
            if let Some(ref file_path) = request.binary_file_path {
                if !file_path.is_empty() {
                    // Get file metadata / 获取文件元数据
                    let metadata = std::fs::metadata(file_path)
                        .map_err(|e| format!("Cannot read file '{}': {}", file_path, e))?;
                    let file_size = metadata.len();

                    // Enforce 100MB size limit / 强制执行 100MB 大小限制
                    const MAX_FILE_SIZE: u64 = 100 * 1024 * 1024;
                    if file_size > MAX_FILE_SIZE {
                        return Err(format!("File '{}' is too large (max 100MB)", file_path));
                    }

                    // Read file contents / 读取文件内容
                    let bytes = std::fs::read(file_path)
                        .map_err(|e| format!("Failed to read file '{}': {}", file_path, e))?;

                    // Guess MIME type based on file extension / 根据文件扩展名猜测 MIME 类型
                    let mime = mime_guess::from_path(file_path)
                        .first()
                        .map(|m| m.to_string())
                        .unwrap_or_else(|| "application/octet-stream".to_string());

                    request_builder
                        .header("content-type", mime)
                        .body(bytes)
                } else {
                    request_builder
                }
            } else {
                request_builder
            }
        }

        // Raw content with custom content-type / 带自定义内容类型的原始内容
        crate::app::BodyType::Raw => {
            request_builder
                .header("content-type", request.raw_content_type.as_str())
                .body(request.body_content)
        }

        // No body / 无请求体
        crate::app::BodyType::None => request_builder,
    };

    // Execute the HTTP request / 执行 HTTP 请求
    let response = request_builder
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    // Calculate request duration in milliseconds / 计算请求耗时（毫秒）
    let duration_ms = start.elapsed().as_millis() as u64;
    let status = response.status().as_u16();

    // Collect response headers / 收集响应头
    let headers: Vec<crate::app::Header> = response
        .headers()
        .iter()
        .map(|(name, value)| crate::app::Header {
            key: name.to_string(),
            value: value.to_str().unwrap_or("").to_string(),
        })
        .collect();

    // Get response body as text / 获取响应体文本
    let body = response
        .text()
        .await
        .map_err(|e| format!("Failed to read response body: {}", e))?;

    // Return response data / 返回响应数据
    Ok(ResponseData {
        status,
        body,
        duration_ms,
        headers,
    })
}
