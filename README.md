# Seewo Whiteboard ARM64 (Tauri v2)

希沃白板 ARM64 桌面客户端 - 基于 Tauri v2 + Rust 重写

## 特性

- ✅ **原生 ARM64 支持** - 专为 Windows on ARM 优化
- ✅ **轻量级** - Tauri v2 使用系统 WebView2，体积小、启动快、内存占用低
- ✅ **安全** - Rust 内存安全，CSP 策略保护
- ✅ **完整功能** - 文件导入/导出、打印、全屏、多窗口、系统托盘
- ✅ **自动更新** - 内置更新器支持
- ✅ **GitHub Actions 构建** - 云端自动构建 ARM64 和 x64 版本

## 技术栈

- **前端**: 直接加载 `https://enweb3.seewo.com/` (WebView2)
- **后端**: Rust + Tauri v2
- **IPC**: Tauri Commands + Events
- **打包**: NSIS/MSI 安装包

## 项目结构

```
seewo-tauri/
├── src/
│   └── index.html          # 前端入口，iframe 加载 Web 页面 + electron API 兼容层
├── src-tauri/
│   ├── src/
│   │   └── main.rs         # Rust 后端主程序
│   ├── icons/              # 应用图标 (16/32/64px PNG + 生成的 icon.ico)
│   ├── Cargo.toml          # Rust 依赖配置
│   ├── tauri.conf.json     # Tauri 配置
│   └── build.rs            # 构建脚本（生成 icon.ico）
├── .github/workflows/
│   └── build-tauri.yml     # GitHub Actions 构建流程
└── README.md
```

## 本地开发

### 前置要求

- Rust 稳定版工具链 (`rustup default stable`)
- Windows 10/11 SDK
- WebView2 Runtime
- Node.js 20+ (仅用于 Tauri CLI)

### 安装依赖

```bash
# 安装 Tauri CLI
cargo install tauri-cli

# 或使用 npm
npm install -g @tauri-apps/cli
```

### 运行开发版

```bash
cd src-tauri
cargo tauri dev
```

### 构建发布版

```bash
# ARM64 (需在 ARM64 Windows 上运行)
cargo tauri build --target aarch64-pc-windows-msvc --release

# x64
cargo tauri build --target x86_64-pc-windows-msvc --release
```

## GitHub Actions 自动构建

推送 tag 触发自动构建和发布：

```bash
git tag v1.0.0
git push origin v1.0.0
```

或在 GitHub 网页手动触发 `workflow_dispatch`。

构建产物：
- `Seewo-Whiteboard-ARM64-{version}-Windows.zip` - ARM64 便携版
- GitHub Release 页面自动创建

## 功能映射 (Electron → Tauri)

| Electron API | Tauri 实现 |
|-------------|-----------|
| `BrowserWindow` + `loadURL` | `WebviewWindowBuilder` + `navigate()` |
| `contextBridge` + `ipcMain/Renderer` | `invoke` + `listen` (commands/events) |
| `dialog.showOpenDialog/SaveDialog` | `tauri-plugin-dialog` |
| `shell.openExternal` | `tauri-plugin-opener` |
| `session.on('will-download')` | `tauri-plugin-fs` + 自定义下载处理 |
| `wc.print()` | `webview.print()` |
| 子窗口 `window.open` | `WebviewWindowBuilder` + 监听导航事件 |

## 兼容性

原 Electron 版暴露的 `window.electron` API 已在前端 `index.html` 中通过兼容层实现：

```javascript
window.electron = {
  sendToHost: (type, data) => ...,
  invokeToMain: async (channel, data) => ...,
  listener: (name, cb) => ...,
  invoke: async ({ name, params, callBack }) => ...
}
```

希沃白板 Web 页面无需修改即可工作。

## 许可证

MIT License - 详见 [LICENSE](LICENSE)

## 相关链接

- [原 Electron 版仓库](https://github.com/hanziteng1996/Seewo-ARM64-Build)
- [Tauri v2 文档](https://tauri.app/v2/)
- [Rust 语言](https://www.rust-lang.org/)