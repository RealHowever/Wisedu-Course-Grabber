# 金智教务抢课工具（Wisedu Course Grabber）

这是 [LuBanQAQ/DNUI-Course-Grabber](https://github.com/LuBanQAQ/DNUI-Course-Grabber) 的 Rust 重构版分支，由 RealHowever 维护。

原版只适配大连东软信息学院（DNUI）。本分支把「校园网认证」和「抢课网站目录索引」拆成独立配置，其他使用金智教务（Wisedu）的学校无需改源码即可使用。

## 功能

- Rust 原生 ddddocr 验证码识别（内嵌 ONNX 模型，不依赖 Python/OpenCV）
- 登录、普通/实验轮次选择
- 从所选轮次页面动态识别 `FAWKC` / `TJKC` / `XGKC` 等课程类型
- 分页抓取、搜索过滤、仅显示可选课程、仅显示未满课程
- 多选课程、余量监控、定时开始、重复抢课、保活、暂停与停止
- 可选的掉线自动登录，以及“确认 B 有空位后再退 A”的换课模式
- 内置独立 WebView2 授权窗口，完成校园网认证后只导出选课站点会话

## 站点配置（自定义学校）

程序内「站点配置」页把两类地址分开填写：

| 配置项 | 说明 | DNUI 默认值 |
| --- | --- | --- |
| 学校/站点名称 | 仅用于界面显示 | 大连东软信息学院 |
| 校园网认证入口 | 学校 VPN / 统一认证入口，可留空 | `https://vpn.neuedu.com` |
| 抢课系统地址 | 选课系统协议 + 域名（+ 端口），不能带路径 | `https://xk.neusoft.edu.cn` |
| 抢课系统目录 | 金智教务接口根目录，根目录填 `/` | `/xsxk` |
| 登录页路径 | 相对抢课系统目录的登录页 | `/profile/index.html` |
| 认证窗口允许域名 | 认证/ CAS / SSO 域名后缀，逗号分隔 | `neusoft.edu.cn, neuedu.com` |

点击「保存并应用」后配置写入偏好文件并立即生效，需要重新登录。配置只接受 `https://` 地址；接口目录、登录页路径会做基本安全检查（拒绝 `..`、查询参数等）。

### 如何填写其他学校

1. 浏览器登录学校教务，进入选课页，复制地址栏形如 `https://jw.example.edu.cn/jwxt/profile/index.html` 的地址。
2. 「抢课系统地址」填 `https://jw.example.edu.cn`。
3. 「抢课系统目录」填 `/jwxt`（地址中 `profile` 之前的部分）。
4. 「登录页路径」填 `/profile/index.html`（若学校路径不同则按实际修改）。
5. 「校园网认证入口」填学校 VPN 门户地址；「认证窗口允许域名」补上学校认证域名。

> 本工具依赖金智教务（Wisedu）的接口结构，其他教务系统即使改了地址也无法直接使用。

## 余量监控与掉线恢复

“任意未满课程自动选（无需勾选）”开启后，点击“开始任意课程监控”即可按照官方页面的查询方式持续 `POST {抢课目录}/elective/clazz/list`，请求体携带 `SFYM: "0"`（查询未满课程）。该模式不要求勾选目标，会按查询结果顺序尝试未满且状态可选的课程，并在第一门选课成功后停止，避免一次选中多门。关闭该模式后，普通抢课仍要求先勾选目标课程。A→B 换课继续独立监控 B 的余量。“仅显示未满课程”只影响当前列表显示，当前已选课程仍会保留，便于设置换课。

“掉线自动登录”默认关闭。开启后，仅当接口明确返回选课系统登录页（HTTP 200 HTML）时触发，每个任务最多重新登录一次，并重新进入原课程轮次后继续。普通网络错误、未知 HTML、安全验证页和 VPN 网关错误不会触发反复登录。A→B 换课一旦开始提交退 A，任何结果不确定的状态变更都不会被自动重放，以免重复退选或误判结果。

## 构建

需要 Rust stable（edition 2024）与 MSVC 链接环境；首次构建会下载 Rust ddddocr 依赖和 ONNX Runtime 静态库，耗时较长。

```powershell
cargo build --release
```

输出：`target\release\xk-rust.exe`（本分支使用 MSVC 目标交叉构建时位于 `target\x86_64-pc-windows-msvc\release\xk-rust.exe`）。

## 安全

偏好和课程缓存保存在 `%LOCALAPPDATA%\DNUI-XK\`；配置包含学号、密码和站点地址，不会写入可执行文件目录。授权会话只保存在内存中，不落盘。

## 许可证

本项目采用 [Creative Commons Attribution-NonCommercial 4.0 International (CC BY-NC 4.0)](https://creativecommons.org/licenses/by-nc/4.0/) 许可证。原项目版权归 LuBanQAQ 所有。
