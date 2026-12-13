# Time4Rest

**零弹窗 · 零声音 · 纯本地** 的 macOS & Windows 桌面静默节律条。  
用屏幕边缘的极细渐进色带和超时微粒子，在不打断心流的前提下提醒你起身活动、喝水与护眼。

[**下载最新版本 (macOS / Windows)**](https://github.com/Lvgengshan/Time4Rest/releases/latest)

[docs/screenshots/hero-overtime.png]

## 3 步上手

1. **安装并启动**：打开后不占 Dock / 任务栏，安静驻留在 **macOS 顶部菜单栏** 或 **Windows 系统托盘**。
2. **专注工作**：屏幕边缘出现一条鼠标完全穿透的极细色带，随时间从 **浅绿 → 暖黄 → 珊瑚红** 渐进；超时后边缘会缓缓浮现微粒子（光点 / 微雪 / 细雨）温和提醒。
3. **起身休息**：喝口水、远眺片刻，按 **`⌘⇧R`**（Windows：**`Ctrl+Shift+R`**）一键重置并记录今日休息次数；开会或投屏时按 **`⌘⇧H`**（Windows：**`Ctrl+Shift+H`**）秒藏。

## 界面一览

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/tray-menu.png" alt="系统托盘菜单" /><br />
      <sub>菜单栏 / 系统托盘：查看进度、重置、暂停与投屏免打扰</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/settings.png" alt="偏好设置面板" /><br />
      <sub>偏好设置：时长、贴边、光点/微雪/细雨特效与按键录制快捷键</sub>
    </td>
  </tr>
</table>

## 下载与安装

前往 [**Releases 页面**](https://github.com/Lvgengshan/Time4Rest/releases/latest) 下载：

- **macOS（Apple Silicon & Intel 通用版）**：下载 `.dmg` 拖入 `Applications`。首次打开如提示“无法验证开发者”，前往 **系统设置 → 隐私与安全性 → 仍要打开**（若提示“已损坏”，在终端运行 `xattr -cr /Applications/Time4Rest.app`）。
- **Windows 10 / 11（64 位）**：下载 `.msi` 或 `.exe` 直接安装（已内嵌离线 WebView2，无需联网）。

## 默认快捷键（支持按键自定义）

| 操作 | macOS | Windows |
| :--- | :--- | :--- |
| 立即休息并重置 | `⌘ + Shift + R` | `Ctrl + Shift + R` |
| 隐藏 / 显示色带 | `⌘ + Shift + H` | `Ctrl + Shift + H` |

> **隐私承诺**：无账号、零联网、不做弹窗与锁屏，配置与计数仅保存在本机。

<details>
<summary>开发者：从源码构建</summary>

```bash
pnpm install
npm run tauri dev
npm test && node --test tests/effects.test.mjs
npm run tauri build
```

</details>
