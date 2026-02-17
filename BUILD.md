# Swift HTTP Tester - 跨平台构建指南

## 当前已构建的平台

- **macOS ARM64** (Apple Silicon): `dist/swift-macos-arm64` (2.9MB)
- **macOS x64** (Intel): `dist/swift-macos-x64` (3.2MB)
- **macOS Universal** (兼容两种架构): `dist/swift-macos-universal` (6.1MB)

## 如何运行

### macOS
```bash
# ARM64 (Apple Silicon)
./dist/swift-macos-arm64

# Intel x64
./dist/swift-macos-x64

# Universal binary (推荐 - 兼容两种架构)
./dist/swift-macos-universal
```

### Windows
```powershell
# 需要先构建 Windows 版本
.\build.ps1
# 然后运行
.\dist\swift-windows-x64.exe
```

### Linux
```bash
# 需要先构建 Linux 版本
./build.sh
# 然后运行
./dist/swift-linux-x64
```

## 跨平台构建

### 1. 安装编译目标

```bash
# macOS (在 macOS 上运行)
rustup target add x86_64-apple-darwin aarch64-apple-darwin

# Windows (在 Windows 上运行)
rustup target add x86_64-pc-windows-msvc

# Linux (在 Linux 上运行)
rustup target add x86_64-unknown-linux-gnu

# 或者一次性安装所有目标
rustup target add x86_64-apple-darwin aarch64-apple-darwin x86_64-pc-windows-msvc x86_64-unknown-linux-gnu
```

### 2. 使用构建脚本

**在 macOS/Linux 上:**
```bash
chmod +x build.sh
./build.sh
```

**在 Windows 上:**
```powershell
.\build.ps1
```

### 3. 手动构建特定平台

```bash
# macOS ARM64
cargo build --release --target aarch64-apple-darwin

# macOS Intel
cargo build --release --target x86_64-apple-darwin

# Windows
cargo build --release --target x86_64-pc-windows-msvc

# Linux
cargo build --release --target x86_64-unknown-linux-gnu
```

## 输出文件说明

| 文件 | 平台 | 说明 |
|------|------|------|
| `swift-macos-arm64` | macOS (Apple Silicon) | M1/M2/M3 芯片 Mac |
| `swift-macos-x64` | macOS (Intel) | Intel 芯片 Mac |
| `swift-macos-universal` | macOS (Universal) | 兼容两种架构的 Mac |
| `swift-windows-x64.exe` | Windows | 64 位 Windows |
| `swift-linux-x64` | Linux | 64 位 Linux |

## 注意事项

1. **macOS Universal Binary**: 这是一个"胖二进制"文件，包含 ARM64 和 x86_64 两种架构的代码，可以在任何 Mac 上运行。

2. **跨平台编译**:
   - 从 macOS 编译 Windows/Linux: 需要额外的交叉编译工具链
   - 从 Windows 编译 macOS/Linux: 需要额外的交叉编译工具链
   - 从 Linux 编译 macOS/Windows: 需要额外的交叉编译工具链

   最简单的方式是在每个平台上分别构建。

3. **代码签名**:
   - macOS: 在分发前可能需要代码签名，否则可能会被 Gatekeeper 阻止
   - Windows: 可能需要使用 signtool 进行签名

4. **依赖项**:
   - 可执行文件是静态链接的，不需要额外的依赖
   - 所有必需的库都已打包在可执行文件中

## 构建优化

当前使用以下优化配置：
```toml
[profile.release]
opt-level = "z"     # 优化大小
lto = true          # 链接时优化
codegen-units = 1   # 单个代码生成单元
panic = "abort"     # 减小二进制大小
strip = true        # 移除符号表
```

这些设置使可执行文件尽可能小（约 3MB）。
