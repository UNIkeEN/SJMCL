[English](../CHANGELOG.md) · **简体中文**

SJMCL 遵循 [语义化版本规范 2.0.0](https://semver.org/lang/zh-CN/)。

## 1.5.0

`2026-12-04`

- 🌟 新增“减弱动态效果”选项，支持关闭界面动画。#2144 @NopeCharon @UNIkeEN
- 🌟 支持部分对话框按回车键确认。#2145 @NopeCharon @UNIkeEN
- 🌟 支持单独检查更新特定模组，优化检查更新窗口的信息显示。#2150 @NopeCharon
- 🌟 支持在首页、资源下载页的实例选择菜单中搜索实例。#2191 @UNIkeEN
- 🐛 修复旧版 Forge 的安装问题，并根据所选 Java 的架构匹配原生库。#2107 @xunying123
- 🐛 完善 Java 运行时的选择与检测，修复部分平台无法正确下载 Mojang Java 的问题。#2107 @xunying123
- 🐛 修复不受 Fabric 或 Quilt 支持的游戏版本加载器列表错误的问题。#2130 @NopeCharon
- 🐛 修复无法获取 Minecraft 1.21 对应 NeoForge 版本的问题。#2142 @SanDiegoPolis
- 🐛 在模组加载器列表中隐藏停止支持的 Cleanroom 0.7.0 及以上版本。#2149 @CiiLu @UNIkeEN
- 🐛 修复重新打开模组更新对话框后，旧检查结果影响当前检查的问题。#2150 @NopeCharon
- 🐛 在受支持的平台上，为 LWJGL 应用 Mojang 修补后的 FreeType 依赖，以应对安全问题。#2182 @xunying123 @UNIkeEN
- 🛠 在部分场景引入基于启动器图标制作的新加载动画。#2180 @NopeCharon @UNIkeEN @RobertZhang0901
- 🇷🇺 新增启动器界面的俄语支持。#2136 @CotalorrEE0000 @UNIkeEN
- 🌐 修复多语言文本中的缺失项与翻译错误。#2146 @HsxMark
- 📦 更新多项前后端依赖。#2137 #2158 #2160 #2166 #2168 #2174 #2186 #2187 #2189 @CotalorrEE0000 @xunying123 @UNIkeEN @dependabot[bot]
- 📦 补全 macOS 安装包中西班牙语的本地化元信息。@UNIkeEN
- 工作流：
   - 为 Rust 安全审计自动创建的 Issue 添加标签。#2148 @pangbo13
   - 新增前端开发预览 Skill，用于复现界面问题、检查视觉改动。#2170 @UNIkeEN

## 1.4.1

`2026-11-07`

- 🐛 修复导入部分 MultiMC 格式整合包时，游戏文件遗漏的问题。#2116 @NopeCharon @UNIkeEN
- 🐛 修复导入 MultiMC 格式整合包时无法识别 Quilt 加载器的问题。#2117 @NopeCharon
- 🐛 修复导入 Modrinth 整合包时错误安装服务端文件的问题。#2118 @NopeCharon @zaixiZaixiSJTU
- 🐛 修复 LWJGL Unsafe Agent 应用范围过广的问题。#2123 @xunying123 @UNIkeEN
- ⚡️ 提升 CurseForge 资源版本列表的加载速度。#2103 @xunying123
- 📦 更新多项依赖至补丁版本。#2125 #2126 #2128 @dependabot[bot]

## 1.4.0

`2026-10-25`

- **🔥 下载系统重构：**
   - **修复下载超时机制的缺陷与异常占用 CPU 的问题。#1952 #2065** @NTS-Official @UNIkeEN
   - **支持任务持久化，现在启动器重启后可以继续下载未完成的任务。#1952** @ToolmanP
   - **优化断点续传、自动重试、备用源切换与任务依赖机制。#1952 #2023 #2072** @ToolmanP @xunying123 @UNIkeEN
- **🔥 焕新的液态玻璃效果，带来更清透的视觉体验。#2022 @UNIkeEN @baiyuansjtu @Stya-hr**
- 🌟 支持读取 Minecraft 26.x 格式的世界基础数据。#1893 @icgnos @UNIkeEN
- 🌟 新增用于提交下载与管理任务的 MCP 接口。#1952 @ToolmanP @UNIkeEN
- 🌟 支持游戏崩溃窗口在指定延迟后自动关闭。#1976 @Dainsleif233 @UNIkeEN
- 🌟 社区新闻新增 MUA 联合源与小站高校社区源（由 JSUMC 提供 API 服务）。#2025 #2031 @Dainsleif233 @zaixiZaixiSJTU
- 🌟 优化各处卡片列表的用户体验。#2070 #2095 @NoirHare @muqi132
- 🐛 修复安装失败后的加载器状态同步问题，修正 Cleanroom 依赖库路径不一致的问题。#2023 @xunying123
- 🐛 修复社区新闻源列表页面的显示对齐与加载问题。#2037 #2074 @zaixiZaixiSJTU
- 🐛 修复 Linux 平台下中文更新页面的跳转链接错误。#2057 @xunying123
- 🐛 修复部分场景下，前置依赖资源无法下载的问题。#2081 @66CF @UNIkeEN
- 🐛 修复第三方皮肤或披风下载失败导致角色信息无法加载的问题，必要时使用默认皮肤。#2092 @xunying123
- 🐛 修复加载版本列表时无法切换模组加载器类型的问题。#2094 @NoirHare
- 🛠 禁用 Linux 平台的窗口透明效果。#1952 @ToolmanP
- 🛠 更新鸣谢页面中的 SCL 官网链接。#2063 @suhang12332
- 📦 更新多项依赖至补丁版本。#2017 #2020 #2021 #2024 #2064 #2066 #2084 @dependabot[bot] @UNIkeEN
- 📦 将 AUR 软件包的 `libsoup` 依赖修正为 `libsoup3`。#2035 @KodateMitsuru
- 工作流：
   - 修复缺少商店图标导致 Snap 发布失败的问题。#2027 @pangbo13
   - 新增组件前端预览 Skill，更新 `AGENTS.md` 中的项目结构说明。@UNIkeEN
- 文档：
   - 新增简体中文贡献指南与安全指南。#1964 @VhahahaV

## 1.3.2

`2026-10-08`

- 🐛 修复玩家名称过长时，首页头像被挤压的显示问题。#1978 @LuLu-ling
- 🛠 对于不支持 Cleanroom 的实例，不再显示其安装卡片。#1967 @VhahahaV
- 🛠 更换游戏服务器的状态查询库，移除已停止维护的依赖。#1972 @tangge233 @UNIkeEN
- 🛠 更新 Cleanroom 模组加载器的镜像下载源。#2016 @CiiLu
- 📦 更新启动器与 CLI 的 MCP 相关依赖。#1979 #2005 @xunying123
- 📦 更新部分 Rust 依赖，修复安全审计发现的若干问题。#2003 @tangge233 @UNIkeEN @w1049
- 📦 更新前端依赖 `next` 至补丁版本。#2012 @dependabot[bot]
- 工作流：
   - 为 Rust 后端新增安全审计工作流。#1975 #2003 @tangge233 @UNIkeEN @w1049

## 1.3.1

`2026-09-16`

- 🌟 支持管理子文件夹中的模组，以适配部分模组加载器。#1960 #1962 @xunying123 @w1049 @UNIkeEN
- 🌟 支持在皮肤预览时将皮肤保存至本地。#1961 @UNIkeEN
- 🐛 修复获取存档列表失败时错误清空资源包信息的问题。#1945 @VhahahaV
- 🐛 修复下载 Quilt 时元数据解析失败的问题。#1946 @VhahahaV @xunying123 @UNIkeEN
- 🐛 修复导入 Modrinth 整合包时无法识别 Quilt 加载器的问题。#1947 @w1049
- 🐛 修复启动器启动过程中对话框显示顺序错误的问题。#1949 @UNIkeEN
- 🐛 修复模组更新对话框的若干逻辑与文案显示问题。#1968 @UNIkeEN
- ⚡️ 精简配置解析与 Deeplink 的相关依赖，降低构建开销。#1943 #1944 @VhahahaV
- 💄 重构部分代码以提升代码风格与可维护性。
- 📦 更新前端依赖 `next` 至补丁版本。#1955 @dependabot[bot]
- 📦 将本项目最低 Rust 版本更新至 1.98.1。#1958 @ToolmanP @UNIkeEN @w1049

## 1.3.0

`2026-09-07`

- **🔥 支持 Cleanroom 模组加载器。#1909 #1926** @CiiLu @UNIkeEN @xunying123
- 🌟 支持部分特殊情况下，已安装模组的潜在不兼容提示。#1870 @UNIkeEN @xunying123
- 🌟 支持 Minecraft 26.2 所需的原生库。#1874 @xunying123
- 🌟 支持查看子文件夹中的投影原理图。#1880 @UNIkeEN
- 🌟 记录并显示导入整合包实例的版本。#1886 @CiiLu
- 🌟 在游戏日志、游戏崩溃窗口使用自定义标题栏，统一视觉样式。#1888 @UNIkeEN @3gf8jv4dv
- 🌟 启动时自动清理过期的下载缓存。#1892 @icgnos @UNIkeEN
- 🐛 修复微软账户会话过期导致游戏无法启动的问题。#1868 @xunying123
- 🐛 修复与优化一系列界面显示问题。#1889 #1899 #1903 #1913 @icgnos @UNIkeEN @3gf8jv4dv @CiiLu
- 🐛 修复旧版 Forge 实例中游戏参数重复的问题。#1897 @xunying123
- 🐛 修复 NeoForge 实例中离线账户自定义皮肤失效的问题。#1906 @xunying123
- ⚡️ 通过本地筛选提升资源版本的加载性能。#1869 @xunying123
- ⚡️ 提升资源下载-版本选择弹窗的前端页面性能。#1908 @Okabe-Rintarou-0
- 🛠 启动游戏时，若未选择账户则跳转至账户页面。#1921 @CiiLu
- 🌐 更新资源分类的相关翻译，同步上游网站。#1902 @3gf8jv4dv
- 📦 更新多项依赖至补丁版本。#1860 #1871 #1872 #1904 @dependabot[bot] @UNIkeEN
- 工作流：
   - 将 Homebrew 分发从自托管 Tap 切换至 Homebrew Cask。#1923 @wu21-web

## 1.2.0

`2026-07-13`

- 🌟 支持使用预设组合快速设置游戏分辨率。#1751 #1759 @UNIkeEN @3gf8jv4dv
- 🌟 支持为新建实例自动设置启动器支持的所有语言。#1755 @HsxMark @3gf8jv4dv
- 🌟 支持自定义游戏日志窗口的字体。#1770 @UNIkeEN @3gf8jv4dv
- 🌟 支持从 HMCL 新版本（3.16+）导入角色与认证服务器信息。#1781 @CiiLu
- 🌟 支持为游戏进程配置网络代理。#1808 @xunying123 @UNIkeEN @3gf8jv4dv
- 🌟 支持为游戏进程选择不同的图形渲染器。#1809 @xunying123 @UNIkeEN
- 🌟 支持为实例移除已安装的模组加载器。#1821 #1844 @xunying123 @UNIkeEN @zaixiZaixiSJTU
- 🌟 支持通过系统右键菜单快速导入 `.mrpack` 格式的整合包。#1824 @zaixiZaixiSJTU @UNIkeEN
- 🐛 修复更换模组加载器后无法启动游戏的问题。#1670 @xunying123
- 🐛 修复与优化一系列界面显示问题。#1691 #1723 #1756 #1778 #1801 #1850 @UNIkeEN @renvlers @HsxMark @3gf8jv4dv @zaixiZaixiSJTU
- 🐛 修复启动参数中启动器元信息格式不规范的问题。#1724 @xunying123
- 🐛 修复在部分 Linux 发行版下，从移动存储介质运行启动器时错误显示警告的问题。#1727 @xunying123 @UNIkeEN
- 🐛 修复 NeoForge 与 OptiFine 版本列表的排序与显示问题。#1728 #1813 @xunying123
- 🐛 修复早期 macOS 平台下启动器白屏的问题。#1799 @UNIkeEN @hans362 @1357310795
- 🐛 修复 Windows 非便携版本无法自动更新的问题。#1810 @pangbo13
- 🐛 修复启动参数中自定义信息对 1.13+ 版本游戏无效的问题。#1811 @xunying123
- 🐛 修复 Modrinth 整合包资源版本显示重复的问题。#1812 @xunying123
- 🐛 修复部分 Fabric 模组元信息因格式不规范而无法显示的问题。#1823 @pangbo13
- 🐛 修复通过 MCP 服务创建新实例时，无法修改实例图标的问题。#1846 #1848 @xunying123
- ⚡️ 优化资源搜索体验。#1589 #1853 @xunying123 @UNIkeEN
- ⚡️ 提升外观设置页面的加载性能。#1786 @HsxMark @UNIkeEN
- ⚡️ 提升游戏日志窗口的深色模式显示效果。#1793 @zaixiZaixiSJTU @funkthesky-ops @RobertZhang0901
- 🛠 调整部分设置项的显示样式与描述。#1694 #1710 #1750 @UNIkeEN @baiyuansjtu @3gf8jv4dv
- 🛠 调整帮助、关于页面的部分条目与链接。#1717 #1746 @3gf8jv4dv @xunying123 @UNIkeEN
- 🛠 根据 CurseForge 要求，为指向其的资源下载请求添加 API Key。#1725 @xunying123
- 🛠 更换内置实例图标中 NeoForge 与 Forge 的图标资源与默认设置。#1748 #1841 @HsxMark @UNIkeEN
- 🛠 移除 Forge 和 Fabric 版本列表的发行类别显示。#1795 @UNIkeEN @3gf8jv4dv
- 🛠 当选中实例启用了特定游戏设置时，在全局游戏设置页面进行提示。#1835 @baiyuansjtu
- 💄 重构部分后端代码以提升构建速度、代码风格与可维护性。#1776 #1777 #1780 #1782 #1822 @ToolmanP @UNIkeEN
- 🌐 更新启动器界面文本的多语言翻译。#1718 #1719 #1720 #1745 #1768 #1819 #1829 #1837 #1849 @3gf8jv4dv @xunying123 @w1049 @UNIkeEN
- 🇪🇸 启动器界面支持西班牙语。#1722 #1749 @UNIkeEN @HsxMark
- 📦 使用 `pnpm` 替换 `npm`。#1700 @pangbo13 @1357310795 @UNIkeEN
- 📦 为 Windows 平台的非便携版本安装程序更新版权信息。#1721 @3gf8jv4dv
- 📦 为 Windows 平台的非便携版本安装程序提供多语言支持。#1731 #1760 @3gf8jv4dv
- 📦 更新多项依赖至补丁版本。#1753 @dependabot[bot] @claude
- 扩展：
   - 为扩展提供自定义的 `toast` 方法，与启动器默认样式保持一致。 @UNIkeEN
   - 新增 `ExtensionUISlotKey.GameErrorWindowOperations` 方法，支持扩展在游戏崩溃窗口提供自定义功能。#1800 @UNIkeEN
- 工作流：
   - 版本发布后自动更新仓库中的更新日志文件。#1711 @pangbo13
   - 支持下载测试工作流中的构建产物。#1715 #1744 #1772 #1820 @pangbo13
   - 新增 AGENTS.md 与部分仓库级 Skills。#1726 @UNIkeEN @ToolmanP @1357310795
- 网页与文档：
   - 更新面向 Snap 与 Winget 安装方式的风险提示。#1729 @pangbo13

## 1.1.3

`2026-06-11`

- 🌟 支持将游戏资源快捷安装到任意实例、快捷安装整合包，优化资源下载的交互体验。#1659 #1677 @UNIkeEN
- 🌟 支持使用自定义 Authlib Injector 启动游戏。#1664 @UNIkeEN
- 🐛 修复实例资源包页面前端状态无法更新的问题。#1673 @baiyuansjtu
- 🛠 调整前端页面折叠面板的响应区域。#1672 @1357310795 @UNIkeEN
- 📦 终止启动器对 Windows 7 的支持。#1680 @3gf8jv4dv @xunying123
- 工作流：
   - 修复 Winget 发版工作流。#1667 #1668 @pangbo13

## 1.1.2

`2026-06-04`

- 🐛 修复登录第三方认证账户时启动器闪退的问题。#1663 @tangge233

## 1.1.1

`2026-06-03`

- 🌟 支持在微软账户 Access Token 过期后自动刷新。#1627 @tangge233
- 🌟 支持为实例单次导入多个资源文件（通过对话框或拖入启动器窗口）。#1630 @UNIkeEN
- 🐛 修复 macOS 平台下无法为模组申请麦克风权限的问题。#1631 @AnemoFlower
- 🐛 修复 Windows 平台下任务栏不显示程序标题的问题。#1637 @UNIkeEN
- 🐛 修复用户在启动器内设置的代理未生效的问题。#1645 @UNIkeEN
- 🐛 修复重新登录对话框与扩展列表页面的显示问题。#1646 #1660 @baiyuansjtu
- 🐛 修复部分场景下实例列表无法加载的问题。#1652 @xunying123
- 🐛 修复安装整合包时重复下载 Fabric API / QF API 模组的问题。#1654 @SALTWOOD
- 🛠 重构前端部分代码，移除 `lodash` 依赖以降低项目复杂性。#1634 @xphost008
- 🛠 在进程初始化期间新增错误处理与对话框提示。#1638 @UNIkeEN
- 🛠 当创建新实例（包括安装整合包）失败时，自动删除新建的实例文件夹，避免用户在重试时产生困惑。#1658 @UNIkeEN
- 🌐 调整与 XBOX 相关的国际化翻译。#1628 @3gf8jv4dv
- 📦 将项目 Rust 升级至 2024 Edition。#1642 #1647 @w1049 @tangge233 @UNIkeEN
- 📦 更新 Tauri 核心库及其插件。#1642 @w1049
- 📦 移除 `jsonwebtoken` 的 `aws_lc_rs` 特性以减少安装包体积。#1662 @UNIkeEN
- 扩展：
   - 为 `MarkdownContainer` 组件新增 Chakra 表格渲染映射，供扩展使用。#1649 @zaixiZaixiSJTU
- 工作流：
   - 新增发版时自动上传 Winget 的工作流，现在可以通过 Winget 便捷安装 SJMCL（Windows 平台）。#1639 @pangbo13
   - 新增适用于 Linux 平台的原生命令行安装脚本。#1643 @pangbo13

## 1.1.0

`2026-05-20`

- **🔥 支持在启动器内查看并管理 Minecraft 好友（实验性功能）。#1617** @UNIkeEN @3gf8jv4dv @suhang12332 @Dainsleif233
- 🌟 实例列表页现在会显示正在下载中的实例。#1580 @icgnos
- 🐛 修复提示 Toast 的显示样式问题。#1599 @Chang-Yo
- 🐛 修复 Linux 平台下已归档第三方依赖的潜在编译问题。#1601 @ToolmanP
- 🐛 修复窗口状态存储的性能问题。@UNIkeEN
- 🐛 修复部分情况下因 Deeplink 注册失败导致的崩溃问题。#1611 @pangbo13
- 🐛 修复部分情况下，账户功能可用性检查失败的问题，提升中国大陆用户体验。#1616 @UNIkeEN @1357310795
- 📦 更新 Tauri 核心库及其插件至最新版本。@UNIkeEN
- 📦 更新 `rmcp` 库至正式版本。#1613 @xunying123
- 扩展：
   - 新增 `setHomeWidgetTitle` 方法，支持扩展动态更新主页组件标题。#1602 @UNIkeEN
   - 新增 `MarkdownContainer`，`FormattedMCText` 等组件供扩展直接使用。@UNIkeEN
   - 支持通过 Deeplink 重新加载扩展，提升开发者体验。#1608 @UNIkeEN
- 工作流：
   - 新增发版时自动上传 Snapcraft 的工作流，现在可以通过 Snapcraft 安装 SJMCL（实验性功能）。#1610 @pangbo13
   - 调整发版工作流顺序、修改 AUR 工作流的校验字段类型。#1612 @pangbo13
   - 新增发版时自动上传 Homebrew 的工作流，现在可以通过 Homebrew 便捷安装 SJMCL（macOS 平台）。#1620 @pangbo13

## 1.0.0

`2026-05-05`

**现已推出 SJMCL 首个正式版本 🚀**

- **🔥 外观更新：**
   - **全新设计的窗口标题栏与顶部导航栏，带来优雅、灵动、跨平台一致的视觉体验。#1444 #1446 #1453 #1464 #1482** @UNIkeEN @no6rainer
   - **全新的启动器预设壁纸，在不同的颜色模式下灵活变化。** @funkthesky-ops @UNIkeEN @Neuteria
- **🔥 核心功能更新：**
   - **支持将实例导出为整合包，支持 Modrinth 与 MultiMC 格式。#1344 #1477** @w1049 @UNIkeEN @Stya-hr
   - **全新发现页，支持在一处浏览 Minecraft 新闻、下载各类游戏资源或搜索本地内容。#1359 #1418 #1514 #1538** @SundayChen @zaixiZaixiSJTU @UNIkeEN
   - **支持安装与修改 Quilt 加载器并同时下载 QF API 模组。#1434 #1459 #1586** @baiyuansjtu @UNIkeEN
   - **支持将整合包、模组、存档等文件拖入启动器窗口以快捷导入。#1561** @UNIkeEN @zaixiZaixiSJTU
- **🔥 智能服务：**
   - **新增启动器 MCP 服务，允许外部 Agent 应用连接以实现自动化控制。#1370 #1475 #1532 #1587** @UNIkeEN @xunying123 @ToolmanP @AinurCody
   - **新增启动器 CLI 工具，基于 MCP 服务提供终端控制能力。** @UNIkeEN
- **🔥 扩展系统：**
   - **新增扩展系统，支持第三方开发者为启动器扩展各类实用功能。#1409 #1487 #1497 #1504 #1509 #1510 #1517 #1521 #1528 #1530 #1547 #1549 #1553 #1556 #1564** @UNIkeEN @Stya-hr @hans362 @xunying123 @zaixiZaixiSJTU
- 🌟 支持修改已安装的 OptiFine 加载器，支持安装 OptiFine 的预览版本。#1374 @xunying123 @baiyuansjtu @UNIkeEN
- 🌟 支持在下载任务列表页清空历史。#1400
- 🌟 支持从 MultiMC 导入角色信息。#1419 @xunying123
- 🌟 以 Deeplink 唤起启动流程时，支持让用户选择待游玩的角色与实例、支持直接进入指定存档或服务器。#1427 #1442 @UNIkeEN
- 🌟 支持在启动器内查看游戏服务器延迟。#1436 @HsxMark
- 🌟 支持为实例添加颜色标签，并按标签分类展示实例。#1447 @UNIkeEN
- 🌟 支持在创建实例时自动下载合适版本的 Java。#1460 @UNIkeEN
- 🌟 支持为受影响的 Minecraft 版本使用来自 HMCL @Glavo 的 LWJGL Unsafe Agent 修复性能问题。#1481 #1568 @w1049 @xunying123
- 🌟 支持手动设置启动游戏时使用的 Java 内存垃圾回收器。#1505 @UNIkeEN
- 🌟 启动器界面支持文言文。#1512 @ff98sha @UNIkeEN @Lawrenclia
- 🌟 支持在 Windows 和 Linux 平台快捷复制屏幕截图以分享。#1526 @zaixiZaixiSJTU
- 🐛 修复与优化一系列界面显示问题。#1379 #1404 #1473 #1563 @UNIkeEN @hbz114514 @baiyuansjtu @zaixiZaixiSJTU @Reqwey
- 🐛 修复部分整合包无法导入的问题。#1392 @Reqwey
- 🐛 修复已安装模组所属加载器识别错误的问题。#1408 @UNIkeEN @w1049 @3gf8jv4dv
- 🐛 修复部分 Minecraft 版本被错误分类为愚人节版本的问题。#1476 @xunying123
- 🐛 修复特定情况下，下载资源导致启动器崩溃的问题。#1496 #1535 @Xiaxiaobaii
- 🐛 修复导入部分整合包时，额外数据包存放位置错误的问题。#1542 @Copilot @3gf8jv4dv
- 🐛 修复 macOS 平台下，系统对话框界面语言错误的问题。#1557 @UNIkeEN
- 🐛 修复更改实例名称后的前端状态同步问题。#1558 @UNIkeEN @xunying123
- 🐛 修复 Windows 平台下，部分场景打开文件夹卡顿的问题。@UNIkeEN
- ⚡️ 延长模组翻译的本地缓存有效期，提升查看已安装模组时的用户体验。#1527 @w1049
- ⚡️ 优化开发模式下的启动器启动速度。#1555 @UNIkeEN
- 🛠 现在创建实例桌面快捷方式的图标，将使用实例与启动器图标合成。#1411 @icgnos @funkthesky-ops @RobertZhang0901
- 🛠 调整部分启动器文档、鸣谢信息的跳转链接。#1426 #1474 @hbz114514 @suhang12332
- 🛠 调整游戏完整性检查等级的默认设置为普通检查。#1428 @HsxMark
- 🛠 启动器上次未正常退出时，显示对话框以提示用户。#1472 @UNIkeEN
- 🛠 调整聚合搜索的快捷键为 Ctrl（Command）+ F。#1544 @zaixiZaixiSJTU
- 🛠 对于微软登录流程中的 XSTS 错误，提供更详细的错误提示。#1571 @zaixiZaixiSJTU @xphost008
- 🛠 调整聚合搜索的结果排序逻辑。#1583 @UNIkeEN
- 🛠 调整部分设置项的位置，“同步与还原” 相关功能将不再展示单独页面。@UNIkeEN
- 🛠 不再支持从 Blessing Skin 系列皮肤站拖动按钮以添加第三方认证服务器。
- 💄 重构部分代码以提升代码风格与可维护性。
- 🌐 更新启动器界面文本的多语言翻译。#1539 @VhahahaV
- 📦 终止为 Linux 平台分发 AppImage 格式。#1573 @pangbo13
- 📦 更新多项依赖至补丁版本。@dependabot[bot] @Codex
- 工作流：
   - 修复 AUR 发版流程中的链接错误。#1416 @KodateMitsuru
   - 为 PR 自动添加标签以指示修改量。#1483 @pangbo13
- 网页与文档：
   - 更新 Code of Conduct 至 3.0 版本。@UNIkeEN
   - 上线基于 VitePress 的全新官网（文档）。@UNIkeEN @baiyuansjtu @hans362 @hbz114514 @KodateMitsuru @Dainsleif233 @Lawrenclia

## 0.8.3

`2026-02-23`

- 🌟 支持在启动器内添加或删除游戏服务器。#1328 @hbz114514 @UNIkeEN @zaixizaiximeow
- 🐛 修复早期游戏版本部分游戏资源丢失的问题。#1341 @icgnos @UNIkeEN
- 🐛 修复从其他启动器导入账户信息时，因微软账户过期而失败的问题。#1368 @xunying123 @UNIkeEN
- 🐛 修复添加认证服务器对话框中服务器地址检查的潜在问题。#1388 @UNIkeEN
- ⚡️ 优化启动流程的用户体验，当缺少 Java 运行时时引导用户下载。#1376 @UNIkeEN
- 🛠 允许用户忽略运行路径检查并关闭警告对话框。#1375 @UNIkeEN
- 🌐 更新启动器界面文本的法语与日语翻译。#1371 @Codex
- 🌐 更新启动器界面文本、相关文档的繁体中文翻译。#1381 #1383 #1390 @3gf8jv4dv
- 📦 更新多项依赖至补丁版本。#1387 @dependabot[bot]
- 工作流：
   - 更新国际化工具脚本。#1122 #1384 @HsxMark
   - 新增实验性 VSCode 扩展，为本项目特别提供若干开发辅助功能。 @UNIkeEN 

## 0.8.2

`2026-02-09`

- 🌟 支持在 Linux 平台使用系统 OpenAL 与 GLFW 启动游戏。#1336 @xunying123 @UNIkeEN
- 🐛 修复 Windows 和 Linux 平台下运行路径检查可能失效的问题。#1347 #1363 @pangbo13 @UNIkeEN
- 🐛 修复资源搜索对话框中，标签列表重复显示的问题。#1354 @SundayChen
- 🐛 修复部分场景下，本地 Java 信息识别错误的问题。#1360 @UNIkeEN @HsxMark
- 🐛 修复实例名称的有效性检查。#1364 @hbz114514 @UNIkeEN
- ⚡️ 优化游戏日志窗口的渲染，减少日志内容较多时的窗口卡顿。#1256 @baiyuansjtu
- ⚡️ 优化中文的资源搜索体验，新增资源作者信息展示、并支持资源版本列表的刷新。#1354 @SundayChen @funkthesky-ops @RobertZhang0901
- ⚡️ 优化 CurseForge 资源的搜索体验，综合考量相关性与热度进行结果展示。#1354 @SundayChen
- 🛠 重置实例特定游戏设置时进行二次确认。#1337 @icgnos
- 🛠 游戏崩溃窗口现在将显示实例的客户端与加载器版本，而非实例名称。#1352 @UNIkeEN
- 🛠 移除启动器内的开发者列表页面。 @UNIkeEN
- 📦 更新多项依赖至补丁版本。#1356 #1357 @dependabot[bot]
- 📦 降级至 Ubuntu 22.04 进行版本发布，以支持 `glibc` 低于 2.39 的部分 Linux 发行版。#1361 @pangbo13 @Minecrafter-Pythoner 
   
## 0.8.1

`2026-01-31`

- 🌟 在临时目录下运行启动器时，弹出对话框提醒。#1326 @UNIkeEN
- 🐛 修复“导入账户信息”功能中缺失的图标资源。#1318 @zaixizaiximeow
- 🐛 修复 NeoForge 资源版本列表未按照发布时间排序的问题。#1327 @icgnos
- 🐛 修复实例列表排序顺序不固定的问题。#1332 @icgnos
- 🐛 修复实例的特定游戏设置-高级设置页面可能导致启动器崩溃的问题。#1345 #1346 @icgnos @UNIkeEN
- 📦 为 Windows 平台的非便捷版本安装程序添加侧边图。#1333 @pangbo13 @Neuteria
- 📦 更新 Tauri 核心库及其插件，更新前端依赖 `next` 至补丁版本。 @UNIkeEN @dependabot[bot]
- 工作流：
   - 修复 AUR 发版工作流中的系列问题。#1319 @KodateMitsuru 
   
## 0.8.0

`2026-01-19`

- **🔥 支持从 HMCL 导入角色与认证服务器信息（实验性功能）。#1255** @xunying123 @UNIkeEN 
- 🌟 支持在下载与更新资源时，自由选择是否为文件名添加简体中文翻译前缀。#1299 @SundayChen
- 🌟 支持在实例模组列表页使用中文译名进行搜索。#1305 @icgnos
- 🐛 修复可能添加重复认证服务器的问题，采用更严格的地址重复判定。#1309 @UNIkeEN
- 🐛 修复简体中文下更新日志的格式问题。#1313 @icgnos
- 🐛 修复对于名称过长的实例，启动对话框关闭按钮被遮挡的问题。#1314 @UNIkeEN
- 🛠 优化通用设置界面的选项排列顺序。#1299 @UNIkeEN @funkthesky-ops @RobertZhang0901
- 📦 为部分 MUA 高校认证服务器内置用于 OAuth 登录的独立 client ID。
- 工作流：
   - 修复发版工作流中的系列问题。#1293 #1300 @pangbo13
   - 为 AUR 提供 Arm64 版本分发支持，并修复相关问题。#1307 #1308 @KodateMitsuru 

## 0.7.0

`2026-01-08`

- **🔥 支持在创建实例时下载与安装 Optifine 加载器。#1149 #1288** @xunying123 @Reqwey @UNIkeEN 
- **🔥 支持 Linux Arm64 平台。#1249** @pangbo13 @Minecrafter-Pythoner
- 🌟 添加 LittleSkin 为预置的第三方认证服务器。#1214 @tnqzh123
- 🌟 在 Windows on Arm 平台首次运行时，添加 OpenGL 兼容性提示。#1225 #1263 @UNIkeEN
- 🌟 为角色头像添加分层立体效果。#1227 @Reqwey
- 🌟 支持使用自定义图像更换实例图标。#1228 #1244 @UNIkeEN
- 🌟 支持导入无模组加载器的特殊整合包。#1235 @Reqwey
- 🌟 当没有实例或角色时，支持从启动界面快速添加实例或角色。#1269 @UNIkeEN @RobertZhang0901 @funkthesky-ops
- 🌟 为游戏日志、游戏崩溃窗口的标题栏添加动态多语言支持。#1282 @UNIkeEN
- 🐛 在下载资源前过滤部分非法文件名。#1229 @UNIkeEN
- 🐛 修复部分外部实例因版本信息文件 `java_version` 字段缺失而无法启动的问题。#1242 @UNIkeEN
- 🐛 修复 macOS 与 Linux 平台下，添加 Java 对话框无法选择目标文件的问题。#1248 @UNIkeEN
- 🐛 修复对于 `26.1-snapshot.1` 版本游戏，无法从官方源获取对应 NeoForge 版本、错误显示为正式版的问题。#1260 @UNIkeEN
- 🐛 修复世界数据对话框的显示问题。#1264 @UNIkeEN
- 🐛 修复 Windows 平台下，启动器窗口位置无法被 QQNT 识别并截图的问题。#1270 @HsxMark
- 🐛 修复更换模组加载器、创建实例等对话框中加载器版本号显示及相关逻辑的问题。#1287 @UNIkeEN
- 🐛 修复 Linux 平台下，自定义启动器壁纸无法显示的问题。#1292 @UNIkeEN @KodateMitsuru
- 🐛 修复 macOS 与 Linux 平台下，部分游戏或资源目录无法打开的问题。#1292 @UNIkeEN @Stya-hr
- 🛠 对于简体中文用户，”自动设置实例语言”设置项调整为默认开启。#1234 @Nova-Squ1
- 🛠 调整启动器日志与游戏日志的存储目录。#1238 @UNIkeEN
- 🛠 在发送统计数据时，计算并发送启动器本身的 SHA-256。#1267 @pangbo13
- 💄 重构部分代码以提升代码风格与可维护性。#1208 #1224 #1247 @UNIkeEN @hbz114514
- 🇫🇷 更新启动器界面文本的法语翻译。#1236 @HsxMark
- 📦 更换 Windows 平台下非便携版本的打包方式，由 MSI 更换为 NSIS。#1257 @pangbo13
- 工作流：
   - 自动更新 MCMod 数据缓存。#1250 @SundayChen 

## 0.6.5

`2025-12-16`

- 🌟 支持下载 Java 25，并相应完善对于新游戏版本 `26.1-snapshot-1` 的支持。#1213 @UNIkeEN
- 🛠 调整启动器配置文件反序列化规则，提升向前兼容性。 @UNIkeEN
- 🇫🇷 更新启动器界面文本的法语翻译。#1210 @LiulianQWQ001 @HsxMark 
   
## 0.6.4

`2025-12-15`

- 🌟 支持开关发现页数据源。#1176 @Dainsleif233 @UNIkeEN
- 🌟 在部分界面新增对于新版 Minecraft 版本系统的提示，提升用户体验。#1197 @UNIkeEN
- 🌟 支持从游戏日志窗口打开原始日志文件。#1206 @baiyuansjtu
- 🐛 修复在模组较多时，前置模组对话框高度超出窗口且无法滚动的问题。#1146 @baiyuansjtu
- 💄 重构部分代码以提升代码风格与可维护性。#1195 @hbz114514
- 🇯🇵 更新启动器界面文本的日语翻译，以修复特定界面的显示错误。#1204 @LAR73
- 📦 更新前端依赖 `next` 至补丁版本。#1199 @dependabot[bot]
- 工作流：
   - 为版本发布工作流增加时间上限，避免因网络原因上传产物失败而阻塞。#1196 @Minecrafter-Pythoner 

## 0.6.3

`2025-12-07`

- 🌟 实例列表支持不同的排序方式，默认游戏版本增序。#1179 @UNIkeEN
- 🐛 修复删除实例后实例列表未同步更新的问题。 @UNIkeEN
- 🐛 修复 macOS 平台下部分系统快捷键（如 `⌘`+`Q`）失效的问题，屏蔽 Windows 平台下部分快捷键。#1175 @UNIkeEN
- 🐛 修复部分提示文本与设置项描述的缺失或错误。#1191 @Reqwey @UNIkeEN
- 🐛 修复 Linux 平台下新增离线角色失败的问题。#1191 @Reqwey
- 🛠 在实例或账户列表不为空时，保证至少自动选择其一。#1174 @UNIkeEN
- 🛠 更新相关逻辑以支持新的 Minecraft 版本号系统。#1187 @UNIkeEN
- 🛠 实例服务器列表不再显示隐藏的服务器信息（如直连记录）。#1189 @no6rainer
- 💄 重构部分代码以提升代码风格与可维护性。 @UNIkeEN
- 📦 更新前端依赖 `next` 等至补丁版本。#1182 #1183 @dependabot[bot]
  
## 0.6.2

`2025-11-26`

- 🐛 修复并重构查询游戏服务器状态的逻辑，支持显示未知游玩人数。#1061 #1157 @pynickle @UNIkeEN 
- 🐛 修复新建实例的客户端清单文件格式问题。#1129 @Reqwey 
- 🐛 修复 macOS 平台下，使用启动器下载的 Mojang Java 无运行权限的问题。#1154 @UNIkeEN 
- 🐛 修复资源下载对话框与模组列表的前端显示问题。#1160 @1357310795 
- 🛠 提供更完善的游戏崩溃报告，包含游戏本体的原生报告文件。#1121 @no6rainer 
- 🛠 更新微软账户登录时的报错提示文本，适应更多情况。 @HsxMark @Reqwey 
- 💄 重构部分代码以提升代码风格与可维护性。 @UNIkeEN 
- 📦 更新前端依赖 `js-yaml` 至补丁版本。#1153 @dependabot[bot]

## 0.6.1

`2025-11-15`

- 🌟 在 macOS 下支持模组申请系统麦克风与摄像头权限。#1144 @UNIkeEN 
- 🐛 修复部分情况下 Minecraft 账户无法登录的问题。#1135 @Reqwey
   
## 0.6.0

`2025-11-9`

- **🔥 支持离线账户从本地文件更换自定义皮肤。#1084** @Reqwey 
- 🌟 支持自动清理较早的启动器日志文件。#1114 @UNIkeEN 
- 🐛 修复部分情况下 NeoForge 加载器无法被识别的问题。#1118 @xunying123 
- 🐛 修复安装整合包时，部分情况下 Forge 加载器下载失败的问题。#1120 @Reqwey 
- 🐛 修复创建或修改客户端清单文件时的序列化问题。#1127 @Reqwey 
- 🐛 修复资源下载对话框中分类标签的显示问题。#1132 @1357310795 
- ⚡️ 提升实例模组列表获取简体中文翻译的性能，重构相关缓存机制。#1106 @Reqwey 
- ⚡️ 支持从多个服务源检查账户功能可用性，提升中国大陆用户体验。#1110 @UNIkeEN 
- ⚡️ 提升实例模组列表与资源包列表的加载速度。#1131 @Reqwey 
- 💄 重构部分代码以提升代码风格与可维护性。 @Reqwey @ToolmanP @UNIkeEN 
- 🇯🇵 更新启动器界面文本的日语翻译。#1124 @LAR73 
- 📦 标记启动器的分类为“游戏”。#1128 @hebingchang 
- 工作流：
   - 由于引入新的 `std` 特性，本项目的 Rust 依赖版本更新至 1.91.0。 @UNIkeEN

## 0.5.1

`2025-10-27`

- 🐛 在 14w02a 及更早版本的游戏实例不再显示不存在的世界难度。#1086 @pynickle 
- 🐛 修复检查更新对话框中，部分场景下更新日志 GitHub 链接失效的问题。#1096 @baiyuansjtu 
- 🐛 修复实例模组列表页中模组名称的显示样式错误。 @UNIkeEN 
- ⚡️ 提升删除实例操作的性能。#1092 @pynickle 
- 🛠 在未安装模组加载器时，调整更改加载器对话框的显示样式。#1107 @Reqwey 
- 工作流：
   - 新增发版时自动上传 AUR（Arch 用户仓库）的工作流。#1062 @KodateMitsuru

## 0.5.0

`2025-10-20`

- **🔥 支持更换或更新已安装实例的模组加载器。#943 #1083 #1085** @xunying123 @baiyuansjtu @UNIkeEN
- **🔥 支持导入并安装 MultiMC 格式的整合包。#1040** @pynickle
- **🔥 新增启动器自身日志系统。#1077 #1079 #1080** @ToolmanP @UNIkeEN
- 🌟 自动检测 Windows 注册表中更多版本的 Java。#1031 @pynickle @UNIkeEN
- 🌟 新增手动输入 Java 路径的对话框，便于 macOS 和 Linux 用户使用。#1074 @UNIkeEN @DragonRock37
- 🐛 修复创建实例对话框中游戏版本列表的交互效果显示问题。#948 @Reqwey
- 🐛 修复聚合搜索对话框的键盘快捷键失效的问题。#1081 @UNIkeEN
- 🛠 现在中文界面下，启动器新版本介绍将优先显示中文。#1070 @pynickle
- 🛠 优化资源搜索对话框与资源版本列表的显示效果。#1087 @SundayChen
- 工作流：
   - 修复繁体中文自动翻译脚本的问题。#1044 @HsxMark
   - 删除已弃用的前端格式化命令，统一为开发指南推荐的命令。#1069 @OrzMiku

## 0.4.4

`2025-10-13`

- 🌟 支持下载和识别 25w14craftmine 版本游戏的 NeoForge 加载器。#1033 @pynickle @UNIkeEN
- 🌟 在聚合搜索中显示最匹配的热门资源搜索结果以快速跳转。#1049 @SundayChen
- 🌟 优化提升 Minecraft 颜色字体的渲染，在浅色模式下提升可读性。#1065 @UNIkeEN @funkthesky-ops @RobertZhang0901
- 🐛 修复从其他启动器导入的实例因库重复而无法启动的问题。#1039 @ModistAndrew @UNIkeEN
- 🐛 修复导入整合包时潜在的安全性问题，避免恶意整合包攻击。#1043 @hans362
- 🐛 修复 1.21.x 版本游戏“继续上次游玩”失效的问题。#1057 @pynickle
- 🐛 修复重试下载任务名称前端显示错误的问题。#1060 @pynickle
- 🛠 调整优化聚合搜索页面的条目展示顺序。#1049 @SundayChen
- 🛠 调整优化启动器初始加载界面的布局。#1056 @HsxMark

## 0.4.3

`2025-10-6`

- 🌟 在深色模式下支持自动调暗启动器壁纸。#983 @UNIkeEN
- 🌟 优化 Windows 平台的 Java 扫描逻辑，增加更多的扫描位置。#1021 #1029 @UNIkeEN @pynickle
- 🌟 优化繁体中文的 Minecraft Wiki 跳转链接。#1027 @pynickle
- 🐛 修复 1.21.x 版本游戏“快速进入世界”失效的问题。#980 @pynickle
- 🐛 修复模组列表、模组信息对话框与启动器设置界面的长文本显示问题。#984 #997 @1357310795
- 🐛 修复部分游戏版本指向的错误 Minecraft Wiki 链接。#994 @pynickle
- 🐛 修复当实例名称存在特定字符时的前端解析问题。#1005 @pynickle
- 🐛 修复模组更新对话框部分文本在深色模式下的显示问题。#1007 @pynickle
- 🐛 修复切换实例后，详情页服务器列表未正确刷新的问题。#1012 @1357310795
- 🐛 修复模组信息、模组更新对话框对特殊模组的信息识别问题。#1016 @SundayChen
- 🐛 修复对于早期游戏版本，自动设置语言为简体中文的功能失效的问题。#1019 @pynickle
- 🐛 修复早期 macOS 平台下启动器白屏的问题。#1023 @1357310795 @hans362
- 🐛 修复文档与帮助界面的错误 MUA 英文版官网链接。#1028 @pynickle
- 🐛 修复 Windows 平台下自动更新可能失败的问题。#1038 @hans362 @1357310795
- 🐛 修复使用 BMCLAPI 时 Forge 与 NeoForge 运行库下载失败的问题。#1042 @xunying123
- 🛠 重构前端实例数据缓存模块以提升稳定性。#1012 @1357310795
- 🛠 在安装 Fabric 时一并下载 Fabric API 模组现在是可选的。#1022 @Nova-Squ1 @UNIkeEN
- 🛠 提前设置游戏进程的优先级以应用于游戏启动阶段。#1034 @pynickle
- 工作流：
   - 当 macOS 签名失败时将默认分发未签名版本并警告，而非抛出错误。#1010 @Minecrafter-Pythoner

## 0.4.2

`2025-09-30`

**本更新提供了重要的安全性更新，建议所有用户安装。**

- 🐛 修复实例设置与资源列表界面的显示问题。#952 @1357310795
- 🐛 修复部分第三方认证源无法使用密码登录的问题。#956 @Reqwey
- 🐛 修复角色名称过长时，启动界面的文本显示问题。#957 @UNIkeEN
- 🐛 优化账户存储格式，避免潜在的安全性问题。#962 @Reqwey @hans362
- 🐛 修复模组信息对话框的显示问题，优化资源版本列表的信息显示。#964 @SundayChen @UNIkeEN
- 🐛 修复从 Modrinth 搜索部分资源时，目标资源的版本列表无法正常显示的问题。#968 @SundayChen
- 🐛 在本地模组列表为空时禁用检查模组更新按钮。#977 @SundayChen
- 💄 重构部分代码以提升代码风格与可维护性。#935 #964 @baiyuansjtu @SundayChen
- 文档：
   - 更新开源协议的附加条款。#960 @ff98sha

## 0.4.1

`2025-09-27`

- 🐛 修复 Java 页面无法正常加载的问题。 @UNIkeEN

## 0.4.0

`2025-09-27`

- **🔥 支持启动器本体的自动更新。#918 #934** @UNIkeEN @hans362
- **🔥 支持从 Mojang 源下载多版本的 Java 运行时。#926** @Nova-Squ1 @UNIkeEN
- 🌟 在设置页面现可一键在文件资源管理器中显示以编辑启动器设置的原始 JSON 文件。#928 @UNIkeEN
- 🌟 补全高级游戏启动选项的相关逻辑。#929 @xunying123
- 🐛 修复模组信息对话框未显示关闭按钮的问题。#921 @SundayChen
- 🐛 修复在实例详情页面间跳转时的路由错误。#942 @UNIkeEN
- 🐛 修复实例详情、资源下载等页面在特定情景下文本显示溢出的问题。#950 @1357310795
- ⚡️ 在主进程启动时，避免重复执行版本号获取逻辑。#937 @ModistAndrew
- 📦 移除未使用的微软客户端密钥环境变量。#949 @Reqwey
- 网页与文档：
   - 更新开源协议的附加条款。#945 @UNIkeEN @ff98sha
   - 在网页添加最新与历史版本的下载页面。 @itray25 @xunying123
- 工作流：
   - 修复编译工作流中 `rustfmt` 组件与 `i686-pc-windows-msvc` 目标未安装的问题。 @UNIkeEN

## 0.3.3

`2025-09-21`

- 🌟 支持自动检测由 PCL 下载的 Java 运行时。#916 @Nova-Squ1
- 🐛 修复当配置的下载缓存目录没有写入权限时程序崩溃的问题。#913 @Nova-Squ1
- 💄 重构部分代码以提升代码风格与可维护性。#908 @w1049
- 🛠 现在实例的模组列表将不再在非开发模式下显示未打包的模组。#915 @UNIkeEN

## 0.3.2

`2025-09-17`

- 🌟 为本地模组的名称和资源描述添加简体中文翻译。#888 @SundayChen  
- 🌟 支持检测由 PCL 创建的实例中的模组加载器。#889 @xunying123  
- 🌟 支持在模组列表界面删除本地模组。#895 @KiloxGo  
- 🌟 在 macOS 平台新增分享截图的功能，提供和访达相似的图片分享体验。#903 @UNIkeEN  
- 🌟 当启动器语言为简体中文时，支持在创建游戏实例后跳过其辅助功能选项并自动设置实例语言。#907 @UNIkeEN  
- 🐛 修复在登录第三方认证源时，取消选择角色后无法再新增角色的问题。#892 @Reqwey  
- 🐛 修复包含重试的下载任务完成后，未正确进行实例列表刷新等操作的问题。#893 @Reqwey  
- 🐛 修复旧版本 Forge 库下载不完整的问题。#896 @Reqwey  
- 🐛 修复导出崩溃报告时，启动命令中的访问令牌未被隐藏的问题。#910 @Reqwey  
- 🛠 现在下载模组资源时，默认文件名将包含可能的中文翻译。#888 @SundayChen  
- 🛠 实例设置等处的编辑框现在会在失去焦点时自动保存。#888 @SundayChen  
- 📦 调整开发模式的默认游戏目录为与编译产物同级。

## 0.3.1

`2025-09-13`

- 🐛 修复登录流程中 设备授权响应 与 账户资料 可能不完整的问题。#875 @Reqwey
- 🐛 修复通过 OAuth（Ygg Connect 提案）登录到第三方认证源时玩家信息不完整的问题。#882 @Reqwey
- 🐛 修复使用邮箱密码登录到第三方认证源时访问令牌可能无效的问题。#885 @Reqwey
- 🛠 重构系统工具类方法的前端接口函数。#883 @baiyuansjtu
- 📦 更换新的 SJTU 紫气东来门内置背景。@UNIkeEN @GNWork
- 工作流：
   - 自动上传发布构建产物到 SJMC 的自有服务器。#880 @Minecrafter-Pythoner @hans362

## 0.3.0

`2025-09-05`

- **🔥 在下载页面添加模组名称的简体中文翻译，支持中文搜索。#851** @SundayChen @UNIkeEN
- 🌟 在下载页面添加部分资源描述的简体中文翻译。#851 @SundayChen
- 🌟 支持从模组信息对话框跳转至对应的 MCMod 页面。#851 @SundayChen
- 🌟 支持 Windows Arm64 平台。#867 @Minecrafter-Pythoner
- 🐛 修复联网配置同步时令牌计时更新失效的问题。#852 @Nova-Squ1
- 🐛 修复因重试下载模组加载器导致启动参数重复的问题。#860 @Reqwey
- 📦 更新前端依赖 `next` 至最新版本。#869 @dependabot[bot]
- 工作流:
   - 同步前端的 `npm` 和 `pnpm` 锁定文件。#861 #862 @pangbo13 @Minecrafter-Pythoner

## 0.2.0

`2025-08-22`

- 🔥 **支持整合包的导入与安装。#792** @Reqwey @UNIkeEN  
- 🔥 **在创建 Fabric 实例时自动下载 Fabric API 模组。#844** @SundayChen  
- 🌟 支持启动游戏时直接进入存档（快速单人模式）。#788 @baiyuansjtu  
- 🌟 支持启动旧版本游戏时直接进入服务器（快速多人模式）。@UNIkeEN  
- 🌟 下载模组时新增前置依赖模组的提示。#794 @SundayChen  
- 🌟 在 Java 下载对话框中添加 BellSoft 分发源的跳转支持。#806 @baiyuansjtu  
- 🌟 新增面向新用户的沉浸式功能导览。#821 @UNIkeEN  
- 🌟 基于 crashmc 网站新增更多游戏崩溃时的日志分析匹配规则。#826 @itray25  
- 🌟 优化实例创建、模组更新及资源下载过程中的用户界面与操作体验。@itray25 @SundayChen  
- 🐛 修复资源下载对话框自动筛选游戏版本错误的问题，异常情况默认显示全部游戏版本。#790 @SundayChen  
- 🐛 修复因 classpath 重复导致的启动错误。@Reqwey  
- 🐛 修复启动按钮的快速跳转因未编码实例 ID 产生的路由错误。#795 @UNIkeEN  
- 🐛 修复截图与世界列表页面中的排序错误；页面挂载时自动刷新截图。@UNIkeEN  
- 🐛 修复游戏时长记录错误的问题。#815 @UNIkeEN  
- 🐛 修复 Windows 平台下自定义游戏窗口标题无效的问题。#827 @ModistAndrew  
- 🐛 修复因（第三方认证源）账户令牌过期，无法进入游戏服务器的问题。#846 @Reqwey  
- ⚡️ 避免在版本比较中不必要的缓存回退请求。#799 @UNIkeEN  
- ⚡️ 使用并发 future 提升游戏文件校验速度。#819 #836 @xunying123  
- 💄 重构部分代码以提升代码风格与可维护性。  
- 📦 DMG 安装包文件本身现使用全新设计的磁盘图标，与应用图标相区分。@Neuteria  
- 📦 更新 Tauri 核心库及其插件。  
- 工作流：  
   - 修复夜间构建流程中的版本号问题。#791 @Minecrafter-Pythoner  
   - 从差异的提交信息生成 changelog 草稿，用于版本发布。#793 @pangbo13  
   - 跟随 CodeQL 指引，为 GitHub Actions 工作流文件添加权限。#817 @Minecrafter-Pythoner  

## 0.1.1

`2025-08-01`

- 🌟 添加对 HMCL 自定义 JVM 参数 `primary_jar_name` 的支持。#756 @Reqwey  
- 🌟 导出的崩溃报告中现在包含完整的启动命令。#775 @UNIkeEN  
- 🌟 启动页新增按钮，用于快捷跳转至实例设置页面。#777 @UNIkeEN  
- 🐛 修复搜索 CurseForge 资源时无法连接服务器的问题。 
- 🐛 修复删除实例后路由错误及实例数据获取失败的问题。#758 @UNIkeEN  
- 🐛 修复启动过程中手动取消，弹出游戏错误窗口的问题。#761 @Reqwey  
- 🐛 修复实例详情页基本信息组件的文本换行问题。#766 @UNIkeEN  
- 🐛 修复每次启动前未刷新 Java 列表的问题。#772 @UNIkeEN  
- 🐛 修复上传同名自定义背景图时缓存未更新的问题。#776 @baiyuansjtu  
- 🐛 修复启动命令工作目录设置不正确的问题。#778 @xunying123  
- 🐛 修复资源下载中的用户体验问题，与当前实例匹配的的资源版本将自动展开。#783 @UNIkeEN  
- 🛠 将游戏日志文件移动至指单独的缓存目录。#765 @UNIkeEN  
- 🛠 现在 portable 版本的启动器配置文件和预定义游戏目录位于启动器所在目录。#779 @UNIkeEN  
