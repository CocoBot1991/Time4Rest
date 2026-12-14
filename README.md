<div align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Time4Rest" width="72" />
  <h1>Time4Rest</h1>
  <p><strong>零弹窗 · 零声音 · 纯本地</strong> 的 macOS &amp; Windows 桌面静默节律条</p>
  <p>用屏幕边缘的极细渐进色带和超时微粒子，在不打断心流的前提下提醒你起身活动、喝水与护眼。</p>
  <p>
    <strong>简体中文</strong>
    &nbsp;·&nbsp;
    <a href="README.en.md">English</a>
  </p>
  <p>
    <a href="https://github.com/CocoBot1991/Time4Rest/releases/latest"><strong>下载最新版本 (macOS / Windows)</strong></a>
    &nbsp;·&nbsp;
    <a href="#3-步上手">3 步上手</a>
    &nbsp;·&nbsp;
    <a href="#界面预览">界面预览</a>
    &nbsp;·&nbsp;
    <a href="#下载与安装">安装说明</a>
  </p>
</div>

<p align="center">
  <img src="docs/screenshots/hero-overtime.png" alt="Time4Rest 屏幕边缘节律条与超时微粒子效果" width="100%" />
  <br />
  <sub>屏幕边缘极细节律条 + 超时微粒子（光点 / 微雪 / 细雨），鼠标完全穿透、不遮挡工作区</sub>
</p>

## 3 步上手

1. **安装并启动**：打开后不占 Dock / 任务栏，安静驻留在 **macOS 顶部菜单栏** 或 **Windows 系统托盘**。
2. **专注工作**：屏幕边缘出现一条鼠标完全穿透的极细色带，随时间从 **浅绿 → 暖黄 → 珊瑚红** 渐进；超时后边缘缓缓浮现微粒子温和提醒。
3. **起身休息**：喝口水、远眺片刻，按 **`⌘⇧R`**（Windows：**`Ctrl+Shift+R`**）一键重置并记录今日休息次数；开会或投屏时按 **`⌘⇧H`**（Windows：**`Ctrl+Shift+H`**）秒藏。

## 界面预览

### 菜单栏 / 系统托盘

<p align="center">
  <img src="docs/screenshots/tray-menu.png" alt="Time4Rest 系统托盘菜单" width="100%" />
  <br />
  <sub>随时查看当前进度与今日休息次数，一键重置、暂停或开启投屏免打扰</sub>
</p>

### 偏好设置

<p align="center">
  <img src="docs/screenshots/settings.png" alt="Time4Rest 偏好设置面板" width="380" />
  <br />
  <sub>自定义单轮时长、贴边位置、光点/微雪/细雨特效，并支持直接按键录制全局快捷键</sub>
</p>

## 下载与安装

前往 [**Releases 页面**](https://github.com/CocoBot1991/Time4Rest/releases/latest) 下载最新版本：

- **macOS（Apple Silicon & Intel 通用版）**：下载 `.dmg` 拖入 `Applications`。首次打开如提示“无法验证开发者”，前往 **系统设置 → 隐私与安全性 → 仍要打开**（若提示“已损坏”，在终端运行 `xattr -cr /Applications/Time4Rest.app`）。
- **Windows 10 / 11（64 位）**：下载 `.msi` 或 `.exe` 直接安装（已内嵌离线 WebView2，无需联网）。

## 默认快捷键（支持按键自定义）

| 操作 | macOS | Windows |
| :--- | :--- | :--- |
| 立即休息并重置 | `⌘ + Shift + R` | `Ctrl + Shift + R` |
| 隐藏 / 显示色带 | `⌘ + Shift + H` | `Ctrl + Shift + H` |

> **隐私承诺**：无账号、零联网、不做弹窗与锁屏，配置与计数仅保存在本机。

## AI 模型协作与贡献

| 模型 | 角色 |
| :--- | :--- |
| **Gemini 4 Neon** | 项目规划与统筹 |
| **DeepSeek-V4.1-Flash** | 代码实现 |
| **Claude Sonnet 5.5** | UI 美化 |
| **Codex GPT-6.2 Sol** | 对抗性检验 |

<details>
<summary>开发者：从源码构建</summary>

```bash
pnpm install
npm run tauri dev
npm test && node --test tests/effects.test.mjs
npm run tauri build
```

</details>
