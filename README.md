# Swift HTTP Tester Swift寓意：像"雨燕"一样快速敏捷的 HTTP 测试工具

一个轻量级的 HTTP API 测试工具，类似 Postman，使用 Rust 和 Dioxus 构建。

## 功能特性

- ✅ 支持多种 HTTP 方法（GET, POST, PUT, DELETE, PATCH, HEAD, OPTIONS）
- ✅ 自定义请求头
- ✅ 多种请求体类型：
  - None
  - JSON（带格式化/压缩按钮）
  - Text
  - Form Data（支持文件上传）
  - x-www-form-urlencoded
  - Binary（文件上传）
  - Raw（自定义 Content-Type）
- ✅ 可调整大小的文本框（拖动右下角）
- ✅ JSON 自动格式化显示响应
- ✅ 显示请求耗时和状态码

## 构建状态

### ✅ 已构建平台

| 平台 | 文件 | 大小 | 状态 |
|------|------|------|------|
| macOS ARM64 (Apple Silicon) | `dist/swift-macos-arm64` | 2.9MB | ✅ 已构建 |
| macOS x64 (Intel) | `dist/swift-macos-x64` | 3.2MB | ✅ 已构建 |
| macOS Universal | `dist/swift-macos-universal` | 6.1MB | ✅ 已构建 |
| Windows x64 | `dist/swift-windows-x64.exe` | - | ⚠️ 需在 Windows 上构建 |
| Linux x64 | `dist/swift-linux-x64` | - | ⚠️ 需在 Linux 上构建 |

## 快速开始

### macOS

直接运行已构建的二进制文件：

```bash
./dist/swift-macos-universal
```

或从源代码构建：

```bash
cargo build --release
./target/release/swift
```

### Windows

在 Windows 上运行：

```powershell
# 安装 Rust
# 下载并运行 rustup-init.exe from https://rustup.rs/

# 克隆项目后构建
cargo build --release

# 运行
.\target\release\swift.exe
```

### Linux

```bash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 构建项目
cargo build --release

# 运行
./target/release/swift
```

## 构建脚本

### macOS/Linux

```bash
chmod +x build.sh
./build.sh
```

这将在 `dist/` 目录下生成所有平台的二进制文件（仅限当前平台可构建的）。

### Windows

```powershell
.\build.ps1
```

## 项目结构

```
swift/
├── src/
│   ├── app.rs          # 主应用 UI
│   └── http_client.rs  # HTTP 客户端逻辑
├── Cargo.toml          # 项目配置
├── build.sh            # Unix 构建脚本
├── build.ps1           # Windows 构建脚本
├── BUILD.md            # 详细构建指南
└── dist/               # 构建输出目录
    ├── swift-macos-arm64
    ├── swift-macos-x64
    └── swift-macos-universal
```

## 开发

### 运行开发版本

```bash
cargo run
```
##效果图
![img.png](img.png)

### 构建优化版本

```bash
cargo build --release
```

## 注意事项

1. **代码签名**：macOS 版本可能需要代码签名才能在其他 Mac 上运行
2. **跨平台编译**：建议在目标平台上直接构建，避免交叉编译的复杂性
3. **静态链接**：所有依赖都打包在可执行文件中，无需额外安装

## 许可证

MIT License
