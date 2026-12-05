**English** · [简体中文](docs/CHANGELOG.zh-Hans.md)

SJMCL follows [Semantic Versioning 2.0.0](http://semver.org/).

## 1.5.0

`2026-12-04`

- 🌟 Add a "Reduce Motion" option to disable UI animations. #2144 @NopeCharon @UNIkeEN
- 🌟 Support confirming certain modals by pressing Enter. #2145 @NopeCharon @UNIkeEN
- 🌟 Support checking individual mods for updates and improve information display in the mod update modal. #2150 @NopeCharon
- 🌟 Support searching for instances in the instance selection menus on the home page and resource download page. #2191 @UNIkeEN
- 🐛 Fix installation issues with legacy Forge versions and match native libraries to the selected Java architecture. #2107 @xunying123
- 🐛 Improve Java runtime selection and detection, and fix an issue where Mojang Java could not be downloaded correctly on certain platforms. #2107 @xunying123
- 🐛 Fix incorrect mod loader lists for Minecraft versions not supported by Fabric or Quilt. #2130 @NopeCharon
- 🐛 Fix an issue where NeoForge versions for Minecraft 1.21 could not be retrieved. #2142 @SanDiegoPolis
- 🐛 Hide unsupported Cleanroom versions 0.7.0 and above from the mod loader list. #2149 @CiiLu @UNIkeEN
- 🐛 Fix an issue where previous check results affected the current check after reopening the mod update modal. #2150 @NopeCharon
- 🐛 Apply Mojang's patched FreeType dependency for LWJGL on supported platforms to address security issues. #2182 @xunying123 @UNIkeEN
- 🛠 Introduce a new loading animation based on the launcher icon in certain scenarios. #2180 @NopeCharon @UNIkeEN @RobertZhang0901
- 🇷🇺 Add Russian language support to the launcher UI. #2136 @CotalorrEE0000 @UNIkeEN
- 🌐 Fix missing entries and translation errors in multilingual UI text. #2146 @HsxMark
- 📦 Update multiple frontend and backend dependencies. #2137 #2158 #2160 #2166 #2168 #2174 #2186 #2187 #2189 @CotalorrEE0000 @xunying123 @UNIkeEN @dependabot[bot]
- 📦 Complete the Spanish localization metadata in the macOS installer. @UNIkeEN
- Workflow:
   - Add labels to Issues automatically created by the Rust security audit. #2148 @pangbo13
   - Add a frontend development preview Skill for reproducing UI issues and reviewing visual changes. #2170 @UNIkeEN

## 1.4.1

`2026-11-07`

- 🐛 Fix an issue where game files were missing when importing certain MultiMC modpacks. #2116 @NopeCharon @UNIkeEN
- 🐛 Fix an issue where the Quilt loader could not be detected when importing MultiMC modpacks. #2117 @NopeCharon
- 🐛 Fix an issue where server-side files were incorrectly installed when importing Modrinth modpacks. #2118 @NopeCharon @zaixiZaixiSJTU
- 🐛 Fix an issue where the LWJGL Unsafe Agent was applied too broadly. #2123 @xunying123 @UNIkeEN
- ⚡️ Improve the loading speed of CurseForge resource version lists. #2103 @xunying123
- 📦 Update multiple dependencies to patch versions. #2125 #2126 #2128 @dependabot[bot]

## 1.4.0

`2026-10-25`

- **🔥 Download System Refactor:**
   - **Fix issues with the download timeout mechanism and abnormal CPU usage. #1952 #2065** @NTS-Official @UNIkeEN
   - **Support task persistence, allowing unfinished downloads to resume after restarting the launcher. #1952** @ToolmanP
   - **Improve resumable downloads, automatic retries, fallback source switching, and task dependency handling. #1952 #2023 #2072** @ToolmanP @xunying123 @UNIkeEN
- **🔥 Revamped liquid glass effects for a clearer and more refined visual experience. #2022 @UNIkeEN @baiyuansjtu @Stya-hr**
- 🌟 Support reading basic world data in the Minecraft 26.x format. #1893 @icgnos @UNIkeEN
- 🌟 Add MCP interfaces for submitting downloads and managing tasks. #1952 @ToolmanP @UNIkeEN
- 🌟 Support automatically closing the game crash window after a specified delay. #1976 @Dainsleif233 @UNIkeEN
- 🌟 Add the MUA Alliance feed and university community feeds to Community News, with API services provided by JSUMC. #2025 #2031 @Dainsleif233 @zaixiZaixiSJTU
- 🌟 Improve the user experience of card lists across the launcher. #2070 #2095 @NoirHare @muqi132
- 🐛 Fix loader state synchronization issues after installation failures and correct inconsistent Cleanroom dependency library paths. #2023 @xunying123
- 🐛 Fix alignment and loading issues on the Community News source list page. #2037 #2074 @zaixiZaixiSJTU
- 🐛 Fix an incorrect redirect link on the Chinese update page on Linux. #2057 @xunying123
- 🐛 Fix an issue where prerequisite resources could not be downloaded in certain scenarios. #2081 @66CF @UNIkeEN
- 🐛 Fix an issue where failures to download third-party skins or capes prevented profile information from loading, falling back to the default skin when necessary. #2092 @xunying123
- 🐛 Fix an issue where the mod loader type could not be switched while loading the version list. #2094 @NoirHare
- 🛠 Disable window transparency effects on Linux. #1952 @ToolmanP
- 🛠 Update the SCL official website link on the acknowledgements page. #2063 @suhang12332
- 📦 Update multiple dependencies to patch versions. #2017 #2020 #2021 #2024 #2064 #2066 #2084 @dependabot[bot] @UNIkeEN
- 📦 Correct the `libsoup` dependency in the AUR package to `libsoup3`. #2035 @KodateMitsuru
- Workflow:
   - Fix a Snap release error caused by a missing store icon. #2027 @pangbo13
   - Add a frontend component preview Skill and update the project structure description in `AGENTS.md`. @UNIkeEN
- Docs:
   - Add Simplified Chinese contribution and security guides. #1964 @VhahahaV

## 1.3.2

`2026-10-08`

- 🐛 Fix an issue where the avatar on the home page was distorted when the player name was too long. #1978 @LuLu-ling
- 🛠 Hide the Cleanroom installation card for instances that do not support it. #1967 @VhahahaV
- 🛠 Replace the game server status query library and remove an unmaintained dependency. #1972 @tangge233 @UNIkeEN
- 🛠 Update the mirror download source for the Cleanroom mod loader. #2016 @CiiLu
- 📦 Update MCP-related dependencies for the launcher and CLI. #1979 #2005 @xunying123
- 📦 Update several Rust dependencies to address issues found during security audits. #2003 @tangge233 @UNIkeEN @w1049
- 📦 Update the frontend dependency `next` to a patch version. #2012 @dependabot[bot]
- Workflow:
   - Add a security audit workflow for the Rust backend. #1975 #2003 @tangge233 @UNIkeEN @w1049

## 1.3.1

`2026-09-16`

- 🌟 Support managing mods in subfolders for compatibility with certain mod loaders. #1960 #1962 @xunying123 @w1049 @UNIkeEN
- 🌟 Support saving skins locally while previewing them. #1961 @UNIkeEN
- 🐛 Fix an issue where resource pack information was incorrectly cleared when retrieving the save list failed. #1945 @VhahahaV
- 🐛 Fix metadata parsing failures when downloading Quilt. #1946 @VhahahaV @xunying123 @UNIkeEN
- 🐛 Fix an issue where the Quilt loader could not be detected when importing Modrinth modpacks. #1947 @w1049
- 🐛 Fix incorrect modal display order during launcher startup. #1949 @UNIkeEN
- 🐛 Fix several logic and text display issues in the mod update modal. #1968 @UNIkeEN
- ⚡️ Streamline dependencies related to configuration parsing and Deeplink to reduce build overhead. #1943 #1944 @VhahahaV
- 💄 Refactor parts of the codebase for better code style and maintainability.
- 📦 Update the frontend dependency `next` to a patch version. #1955 @dependabot[bot]
- 📦 Update the project's minimum supported Rust version to 1.98.1. #1958 @ToolmanP @UNIkeEN @w1049

## 1.3.0

`2026-09-07`

- **🔥 Support the Cleanroom mod loader. #1909 #1926** @CiiLu @UNIkeEN @xunying123
- 🌟 Support potential incompatibility warnings for installed mods in certain special cases. #1870 @UNIkeEN @xunying123
- 🌟 Support native libraries required by Minecraft 26.2. #1874 @xunying123
- 🌟 Support viewing schematics in subfolders. #1880 @UNIkeEN
- 🌟 Record and display the version of instances imported from modpacks. #1886 @CiiLu
- 🌟 Use custom title bars in the game log and game crash windows for a consistent visual style. #1888 @UNIkeEN @3gf8jv4dv
- 🌟 Automatically clean up expired download cache on startup. #1892 @icgnos @UNIkeEN
- 🐛 Fix an issue where expired Microsoft account sessions could prevent the game from launching. #1868 @xunying123
- 🐛 Fix and improve a series of UI display issues. #1889 #1899 #1903 #1913 @icgnos @UNIkeEN @3gf8jv4dv @CiiLu
- 🐛 Fix duplicated game arguments in legacy Forge instances. #1897 @xunying123
- 🐛 Fix custom offline account skins not working in NeoForge instances. #1906 @xunying123
- ⚡️ Improve resource version loading performance through local filtering. #1869 @xunying123
- ⚡️ Improve frontend performance of the resource download version selection modal. #1908 @Okabe-Rintarou-0
- 🛠 Redirect to the account page when launching the game without a selected account. #1921 @CiiLu
- 🌐 Update translations for resource categories to stay in sync with upstream websites. #1902 @3gf8jv4dv
- 📦 Update multiple dependencies to patch versions. #1860 #1871 #1872 #1904 @dependabot[bot] @UNIkeEN
- Workflow:
   - Migrate Homebrew distribution from a self-hosted Tap to Homebrew Cask. #1923 @wu21-web

## 1.2.0

`2026-07-13`

- 🌟 Support quickly setting game resolution using presets. #1751 #1759 @UNIkeEN @3gf8jv4dv
- 🌟 Support automatically setting all languages supported by the launcher for newly created instances. #1755 @HsxMark @3gf8jv4dv
- 🌟 Support customizing the font of the game log window. #1770 @UNIkeEN @3gf8jv4dv
- 🌟 Support importing profiles and authentication server information from newer versions of HMCL (3.16+). #1781 @CiiLu
- 🌟 Support configuring network proxies for game processes. #1808 @xunying123 @UNIkeEN @3gf8jv4dv
- 🌟 Support selecting different graphics renderers for game processes. #1809 @xunying123 @UNIkeEN
- 🌟 Support removing installed mod loaders from instances. #1821 #1844 @xunying123 @UNIkeEN @zaixiZaixiSJTU
- 🌟 Support quickly importing `.mrpack` modpacks through the system context menu. #1824 @zaixiZaixiSJTU @UNIkeEN
- 🐛 Fix an issue where games could not be launched after changing mod loaders. #1670 @xunying123
- 🐛 Fix and improve a series of UI display issues. #1691 #1723 #1756 #1778 #1801 #1850 @UNIkeEN @renvlers @HsxMark @3gf8jv4dv @zaixiZaixiSJTU
- 🐛 Fix an issue where launcher metadata in launch arguments had an invalid format. #1724 @xunying123
- 🐛 Fix incorrect warning messages when running the launcher from removable storage devices on certain Linux distributions. #1727 @xunying123 @UNIkeEN
- 🐛 Fix sorting and display issues in NeoForge and OptiFine version lists. #1728 #1813 @xunying123
- 🐛 Fix a white screen issue on older macOS versions. #1799 @UNIkeEN @hans362 @1357310795
- 🐛 Fix an issue where non-portable Windows versions could not update automatically. #1810 @pangbo13
- 🐛 Fix an issue where custom information in launch arguments did not work for Minecraft versions 1.13 and above. #1811 @xunying123
- 🐛 Fix duplicate version entries displayed for Modrinth modpacks. #1812 @xunying123
- 🐛 Fix an issue where metadata of some Fabric mods could not be displayed due to invalid formats. #1823 @pangbo13
- 🐛 Fix an issue where instance icons could not be modified when creating new instances through the MCP service. #1846 #1848 @xunying123
- ⚡️ Improve the resource search experience. #1589 #1853 @xunying123 @UNIkeEN
- ⚡️ Improve the loading performance of the appearance settings page. #1786 @HsxMark @UNIkeEN
- ⚡️ Improve dark mode rendering in the game log window. #1793 @zaixiZaixiSJTU @funkthesky-ops @RobertZhang0901
- 🛠 Adjust the display style and descriptions of certain settings. #1694 #1710 #1750 @UNIkeEN @baiyuansjtu @3gf8jv4dv
- 🛠 Adjust certain entries and links in the Help and About pages. #1717 #1746 @3gf8jv4dv @xunying123 @UNIkeEN
- 🛠 Add an API Key to resource download requests targeting CurseForge as required by CurseForge. #1725 @xunying123
- 🛠 Replace built-in instance icons and default settings for NeoForge and Forge. #1748 #1841 @HsxMark @UNIkeEN
- 🛠 Remove release category display from Forge and Fabric version lists. #1795 @UNIkeEN @3gf8jv4dv
- 🛠 Show a prompt in global game settings when the selected instance has enabled specific game settings. #1835 @baiyuansjtu
- 💄 Refactor parts of the backend code to improve build speed, code style, and maintainability. #1776 #1777 #1780 #1782 #1822 @ToolmanP @UNIkeEN
- 🌐 Update multilingual translations for launcher UI text. #1718 #1719 #1720 #1745 #1768 #1819 #1829 #1837 #1849 @3gf8jv4dv @xunying123 @w1049 @UNIkeEN
- 🇪🇸 Add Spanish language support to the launcher UI. #1722 #1749 @UNIkeEN @HsxMark
- 📦 Replace `npm` with `pnpm`. #1700 @pangbo13 @1357310795 @UNIkeEN
- 📦 Update copyright information in the non-portable Windows installer. #1721 @3gf8jv4dv
- 📦 Add multilingual support to the non-portable Windows installer. #1731 #1760 @3gf8jv4dv
- 📦 Update multiple dependencies to patch versions. #1753 @dependabot[bot] @claude
- Extensions:
   - Provide a custom `toast` method for extensions, matching the launcher's default style. @UNIkeEN
   - Add the `ExtensionUISlotKey.GameErrorWindowOperations` method, allowing extensions to provide custom features in the game crash window. #1800 @UNIkeEN
- Workflow:
   - Automatically update the changelog file in the repository after releases. #1711 @pangbo13
   - Support downloading build artifacts from test workflows. #1715 #1744 #1772 #1820 @pangbo13
   - Add `AGENTS.md` and some repository-level Skills. #1726 @UNIkeEN @ToolmanP @1357310795
- Web & Docs:
   - Update risk warnings for Snap and Winget installation methods. #1729 @pangbo13

## 1.1.3

`2026-06-11`

- 🌟 Support quickly installing game resources into any instance and quickly installing modpacks, improving the resource download experience. #1659 #1677 @UNIkeEN
- 🌟 Support launching the game with a custom Authlib Injector. #1664 @UNIkeEN
- 🐛 Fix an issue where frontend state could not be updated on the instance resource pack page. #1673 @baiyuansjtu
- 🛠 Adjust the clickable area of collapsible panels in the frontend. #1672 @1357310795 @UNIkeEN
- 📦 End support for Windows 7. #1680 @3gf8jv4dv @xunying123
- Workflow:
   - Fix the Winget release workflow. #1667 #1668 @pangbo13

## 1.1.2

`2026-06-04`

- 🐛 Fix a launcher crash that could occur when logging into third-party authentication accounts. #1663 @tangge233

## 1.1.1

`2026-06-03`

- 🌟 Support automatically refreshing expired Microsoft account access tokens. #1627 @tangge233
- 🌟 Support importing multiple resource files into an instance at once (via modal or drag-and-drop into the launcher window). #1630 @UNIkeEN
- 🐛 Fix an issue on macOS where mods could not request microphone permissions. #1631 @AnemoFlower
- 🐛 Fix an issue on Windows where the application title was not displayed in the taskbar. #1637 @UNIkeEN
- 🐛 Fix an issue where user-configured proxies in the launcher were not applied. #1645 @UNIkeEN
- 🐛 Fix display issues in the re-login modal and the extension list page. #1646 #1660 @baiyuansjtu
- 🐛 Fix an issue where the instance list could not be loaded in certain scenarios. #1652 @xunying123
- 🐛 Fix duplicate downloads of Fabric API / QF API when installing modpacks. #1654 @SALTWOOD
- 🛠 Refactor parts of the frontend code and remove the `lodash` dependency to reduce project complexity. #1634 @xphost008
- 🛠 Add error handling and modal prompts during process initialization. #1638 @UNIkeEN
- 🛠 Automatically remove newly created instance directories when instance creation (including modpack installation) fails, preventing confusion during retries. #1658 @UNIkeEN
- 🌐 Update internationalization translations related to XBOX. #1628 @3gf8jv4dv
- 📦 Upgrade the project to Rust 2024 Edition. #1642 #1647 @w1049 @tangge233 @UNIkeEN
- 📦 Update Tauri core libraries and plugins. #1642 @w1049
- 📦 Remove the `aws_lc_rs` feature from `jsonwebtoken` to reduce package size. #1662 @UNIkeEN
- Extensions:
   - Add `Chakra.Table` rendering mappings to the `MarkdownContainer` component for extension usage. #1649 @zaixiZaixiSJTU
- Workflow:
   - Add a workflow to automatically upload releases to Winget. SJMCL can now be conveniently installed via Winget on Windows. #1639 @pangbo13
   - Add a native command-line installation script for Linux. #1643 @pangbo13

## 1.1.0

`2026-05-20`

- **🔥 Support viewing and managing Minecraft friends directly within the launcher (experimental). #1617** @UNIkeEN @3gf8jv4dv @suhang12332 @Dainsleif233
- 🌟 The instance list page now displays instances that are currently downloading. #1580 @icgnos
- 🐛 Fix styling issues with toast notifications. #1599 @Chang-Yo
- 🐛 Fix potential compilation issues caused by archived third-party dependencies on Linux. #1601 @ToolmanP
- 🐛 Fix performance issues related to window state persistence. @UNIkeEN
- 🐛 Fix crashes caused by deeplink registration failures in certain scenarios. #1611 @pangbo13
- 🐛 Fix failures in account functionality availability checks in certain cases, improving the experience for users in mainland China. #1616 @UNIkeEN @1357310795
- 📦 Update Tauri core libraries and plugins to the latest versions. @UNIkeEN
- 📦 Update the `rmcp` library to its stable release version. #1613 @xunying123
- Extensions:
   - Add the `setHomeWidgetTitle` API, allowing extensions to dynamically update home widget titles. #1602 @UNIkeEN
   - Add components such as `MarkdownContainer` and `FormattedMCText` for direct extension usage. @UNIkeEN
   - Support reloading extensions via deeplink to improve the developer experience. #1608 @UNIkeEN
- Workflow:
   - Add a workflow to automatically upload releases to Snapcraft. SJMCL can now be installed via Snapcraft (experimental). #1610 @pangbo13
   - Adjust the order of release workflows and update validation field types in the AUR workflow. #1612 @pangbo13
   - Add a workflow to automatically upload releases to Homebrew. SJMCL can now be conveniently installed via Homebrew on macOS. #1620 @pangbo13

## 1.0.0

`2026-05-05`

**Introducing the first stable release of SJMCL. 🚀**

- **🔥 UI Updates:**
   - **Redesigned window title bar and top navigation bar, delivering an elegant, dynamic, and cross-platform consistent visual experience. #1444 #1446 #1453 #1464 #1482** @UNIkeEN @no6rainer
   - **New built-in launcher background image with adaptive variations across different color modes.** @funkthesky-ops @UNIkeEN @Neuteria
- **🔥 Core Features:**
   - **Support exporting instances as modpacks, compatible with Modrinth and MultiMC formats. #1344 #1477** @w1049 @UNIkeEN @Stya-hr
   - **A brand-new Discover page, allowing users to browse Minecraft news, download various resources, or search local content in one place. #1359 #1418 #1514 #1538** @SundayChen @zaixiZaixiSJTU @UNIkeEN
   - **Support installing and modifying the Quilt loader, with automatic QF API download. #1434 #1459 #1586** @baiyuansjtu @UNIkeEN
   - **Support dragging modpacks, mods, saves, and other files into the launcher window for quick import. #1561** @UNIkeEN @zaixiZaixiSJTU
- **🔥 Intelligence Services:**
   - **Introduce the MCP service for the launcher, enabling external agent applications to connect for automation control. #1370 #1475 #1532 #1587** @UNIkeEN @xunying123 @ToolmanP @AinurCody
   - **Add a CLI tool for the launcher, providing terminal-based control via the MCP service.** @UNIkeEN
- **🔥 Extension System:**
   - **Introduce an extension system, allowing third-party developers to extend the launcher with various practical features. #1409 #1487 #1497 #1504 #1509 #1510 #1517 #1521 #1528 #1530 #1547 #1549 #1553 #1556 #1564** @UNIkeEN @Stya-hr @hans362 @xunying123 @zaixiZaixiSJTU
- 🌟 Support modifying installed OptiFine loaders and installing preview versions of OptiFine. #1374 @xunying123 @baiyuansjtu @UNIkeEN
- 🌟 Support clearing history in the download task list. #1400
- 🌟 Support importing profiles from MultiMC. #1419 @xunying123
- 🌟 When launching via deeplink, allow users to select the target profile and instance, and directly enter a specified world or server. #1427 #1442 @UNIkeEN
- 🌟 Support viewing game server latency within the launcher. #1436 @HsxMark
- 🌟 Support adding color tags to instances and categorizing them accordingly. #1447 @UNIkeEN
- 🌟 Support automatically downloading a suitable Java version when creating instances. #1460 @UNIkeEN
- 🌟 Support applying the LWJGL Unsafe Agent from HMCL @Glavo to affected Minecraft versions to fix performance issues. #1481 #1568 @w1049 @xunying123
- 🌟 Support manually selecting the Java garbage collector used when launching the game. #1505 @UNIkeEN
- 🌟 Support Classical Chinese (Wenyan) in the launcher UI. #1512 @ff98sha @UNIkeEN @Lawrenclia
- 🌟 Support quickly copying screenshots on Windows and Linux for sharing. #1526 @zaixiZaixiSJTU
- 🐛 Fix and improve a series of UI display issues. #1379 #1404 #1473 #1563 @UNIkeEN @hbz114514 @baiyuansjtu @zaixiZaixiSJTU @Reqwey
- 🐛 Fix an issue where certain modpacks could not be imported. #1392 @Reqwey
- 🐛 Fix incorrect detection of mod loader types for installed mods. #1408 @UNIkeEN @w1049 @3gf8jv4dv
- 🐛 Fix an issue where certain Minecraft versions were incorrectly classified as April Fools versions. #1476 @xunying123
- 🐛 Fix crashes caused by resource downloads in certain scenarios. #1496 #1535 @Xiaxiaobaii
- 🐛 Fix incorrect placement of additional datapacks when importing certain modpacks. #1542 @Copilot @3gf8jv4dv
- 🐛 Fix incorrect system dialog language on macOS. #1557 @UNIkeEN
- 🐛 Fix frontend state synchronization issues after renaming instances. #1558 @UNIkeEN @xunying123
- 🐛 Fix lag when opening folders in certain scenarios on Windows. @UNIkeEN
- ⚡️ Extend the cache lifetime of mod translations to improve the experience when viewing installed mods. #1527 @w1049
- ⚡️ Optimize launcher startup speed in development mode. #1555 @UNIkeEN
- 🛠 Desktop shortcut icons for instances are now generated by combining instance and launcher icons. #1411 @icgnos @funkthesky-ops @RobertZhang0901
- 🛠 Adjust links to certain launcher documentation and acknowledgements. #1426 #1474 @hbz114514 @suhang12332
- 🛠 Set the default level of game integrity checks to ‘normal’. #1428 @HsxMark
- 🛠 Show a modal warning when the launcher did not exit properly last time. #1472 @UNIkeEN
- 🛠 Change the shortcut for aggregated search to Ctrl (Command) + F. #1544 @zaixiZaixiSJTU
- 🛠 Provide more detailed error messages for XSTS errors during Microsoft login. #1571 @zaixiZaixiSJTU @xphost008
- 🛠 Adjust the result sorting logic of aggregated search. #1583 @UNIkeEN
- 🛠 Adjust the placement of certain settings; ‘Sync and Restore’ related features are no longer shown on a separate page. @UNIkeEN
- 🛠 Remove support for dragging buttons from Blessing Skin-based sites to add authentication servers.
- 💄 Refactor parts of the codebase to improve style and maintainability.
- 🌐 Update multilingual translations for the launcher UI. #1539 @VhahahaV
- 📦 Discontinue AppImage distribution for Linux. #1573 @pangbo13
- 📦 Update multiple dependencies to patch versions. @dependabot[bot] @Codex
- Workflow:
   - Fix incorrect links in the AUR release workflow. #1416 @KodateMitsuru
   - Automatically add labels to PRs to indicate the scope of changes. #1483 @pangbo13
- Web & Docs:
   - Update the Code of Conduct to version 3.0. @UNIkeEN
   - Launch a brand-new official website and documentation powered by VitePress. @UNIkeEN @baiyuansjtu @hans362 @hbz114514 @KodateMitsuru @Dainsleif233 @Lawrenclia

## 0.8.3

`2026-02-23`

- 🌟 Support adding and removing game servers directly within the launcher. #1328 @hbz114514 @UNIkeEN @zaixizaiximeow
- 🐛 Fix missing game assets in certain early game versions. #1341 @icgnos @UNIkeEN
- 🐛 Fix failures when importing account information from other launchers due to expired Microsoft accounts. #1368 @xunying123 @UNIkeEN
- 🐛 Fix potential issues with server address validation in the add authentication server modal. #1388 @UNIkeEN
- ⚡️ Improve the startup user experience by guiding users to download Java runtime when it is missing. #1376 @UNIkeEN
- 🛠 Allow users to ignore runtime path checks and close the warning modal. #1375 @UNIkeEN
- 🌐 Update French and Japanese translations of the launcher UI. #1371 @Codex
- 🌐 Update Traditional Chinese translations for the launcher UI and related documentation. #1381 #1383 #1390 @3gf8jv4dv
- 📦 Update multiple dependencies to patch versions. #1387 @dependabot[bot]
- Workflow:
   - Update internationalization tool scripts. #1122 #1384 @HsxMark
   - Add an experimental VSCode extension providing development helper features tailored for this project. @UNIkeEN

## 0.8.2

`2026-02-09`

- 🌟 Support launching the game on Linux using the system-provided OpenAL and GLFW. #1336 @xunying123 @UNIkeEN
- 🐛 Fix an issue where runtime path checks could fail on Windows and Linux. #1347 #1363 @pangbo13 @UNIkeEN
- 🐛 Fix duplicate items in the tag list within the resource search modal. #1354 @SundayChen
- 🐛 Fix incorrect detection of local Java information in certain scenarios. #1360 @UNIkeEN @HsxMark
- 🐛 Fix validation logic for instance names. #1364 @hbz114514 @UNIkeEN
- ⚡️ Optimize rendering performance of the game log window, reducing UI stutter when large amounts of logs are present. #1256 @baiyuansjtu
- ⚡️ Improve the Chinese resource search experience; display resource author information and support refresh of resource version lists. #1354 @SundayChen @funkthesky-ops @RobertZhang0901
- ⚡️ Improve the CurseForge resource search experience by ranking results based on both relevance and popularity. #1354 @SundayChen
- 🛠 Add a secondary confirmation when resetting instance-specific game settings. #1337 @icgnos
- 🛠 The game crash window now displays the instance’s client and loader versions instead of the instance name. #1352 @UNIkeEN
- 🛠 Remove the contributor list page from the launcher. @UNIkeEN
- 📦 Update multiple dependencies to patch versions. #1356 #1357 @dependabot[bot]
- 📦 Downgrade the release worker to Ubuntu 22.04 to support Linux distributions with `glibc` versions lower than 2.39. #1361 @pangbo13 @Minecrafter-Pythoner
   
## 0.8.1

`2026-01-31`

- 🌟 Show a modal warning when the launcher is run from a temporary directory. #1326 @UNIkeEN
- 🐛 Fix missing icon assets in the 'Import account information' feature. #1318 @zaixizaiximeow
- 🐛 Fix an issue where the NeoForge resource version list was not sorted by release date. #1327 @icgnos
- 🐛 Fix inconsistent sorting order in the instance list. #1332 @icgnos
- 🐛 Fix a potential launcher crash caused by the Advanced settings page under specific game settings for instances. #1345 #1346 @icgnos @UNIkeEN
- 📦 Add a sidebar image to the non-portable installer on Windows. #1333 @pangbo13 @Neuteria
- 📦 Update Tauri core libraries and plugins, and update the frontend dependency `next` to a patch version. @UNIkeEN @dependabot[bot]
- Workflow:
   - Fix a series of issues in the AUR release workflow. #1319 @KodateMitsuru
   
## 0.8.0

`2026-01-19`

- **🔥 Support importing profiles and authentication server information from HMCL (experimental). #1255** @xunying123 @UNIkeEN
- 🌟 Support choosing whether to prepend Simplified Chinese translated prefixes to filenames when downloading and updating resources. #1299 @SundayChen
- 🌟 Support searching by Chinese translated names in the instance mod list page. #1305 @icgnos
- 🐛 Fix an issue where duplicate authentication servers could be added, by applying stricter address duplication checks. #1309 @UNIkeEN
- 🐛 Fix formatting issues in the changelog under Simplified Chinese. #1313 @icgnos
- 🐛 Fix an issue where the close button of the launch modal was obscured for instances with long names. #1314 @UNIkeEN
- 🛠 Optimize the ordering of options in the general settings page. #1299 @UNIkeEN @funkthesky-ops @RobertZhang0901
- 📦 Bundle dedicated OAuth client IDs for some MUA university authentication servers.
- Workflow:
   - Fix a series of issues in the release workflow. #1293 #1300 @pangbo13
   - Add Arm64 distribution support for AUR and fix related issues. #1307 #1308 @KodateMitsuru

## 0.7.0

`2026-01-08`

- **🔥 Support downloading and installing the OptiFine loader when creating an instance. #1149 #1288** @xunying123 @Reqwey @UNIkeEN
- **🔥 Add support for the Linux Arm64 platform. #1249** @pangbo13 @Minecrafter-Pythoner
- 🌟 Add LittleSkin as a built-in third-party authentication server. #1214 @tnqzh123
- 🌟 Add an OpenGL compatibility notice on first launch on Windows on Arm platforms. #1225 #1263 @UNIkeEN
- 🌟 Add a layered, pseudo-3D visual effect to player avatars. #1227 @Reqwey
- 🌟 Support replacing instance icons with custom images. #1228 #1244 @UNIkeEN
- 🌟 Support importing special modpacks without a mod loader. #1235 @Reqwey
- 🌟 When no instances or accounts exist, allow quickly adding an instance or account directly from the launch page. #1269 @UNIkeEN @RobertZhang0901 @funkthesky-ops
- 🌟 Add dynamic multi-language support to the titles of the game log and crash report windows. #1282 @UNIkeEN
- 🐛 Filter out certain invalid filenames before downloading resources. #1229 @UNIkeEN
- 🐛 Fix an issue where some external instances failed to launch due to a missing `java_version` field in the version metadata file. #1242 @UNIkeEN
- 🐛 Fix an issue on macOS and Linux where the add Java dialog could not select the target file. #1248 @UNIkeEN
- 🐛 Fix an issue for game version `26.1-snapshot.1` where the corresponding NeoForge version could not be fetched from official sources and was incorrectly shown as a stable release. #1260 @UNIkeEN
- 🐛 Fix display issues in the level data modal. #1264 @UNIkeEN
- 🐛 Fix an issue on Windows where the launcher window position could not be recognized or captured by QQNT. #1270 @HsxMark
- 🐛 Fix display and logic issues related to loader version numbers in mod loader switching and instance creation modals. #1287 @UNIkeEN
- 🐛 Fix an issue on Linux where custom launcher background image could not be displayed. #1292 @UNIkeEN @KodateMitsuru
- 🐛 Fix issues on macOS and Linux where certain game or resource directories could not be opened. #1292 @UNIkeEN @Stya-hr
- 🛠 For Simplified Chinese users, set the “Automatically set instance language” option to enabled by default. #1234 @Nova-Squ1
- 🛠 Adjust the storage locations for launcher logs and game logs. #1238 @UNIkeEN
- 🛠 Compute and include the launcher's own SHA-256 hash when sending statistics. #1267 @pangbo13
- 💄 Refactor parts of the codebase to improve code style and maintainability. #1208 #1224 #1247 @UNIkeEN @hbz114514
- 🇫🇷 Update French translations for the launcher UI. #1236 @HsxMark
- 📦 Replace the bundle format for the non-portable version on Windows, switching from MSI to NSIS. #1257 @pangbo13
- Workflow:
   - Automatically update the MCMod data cache. #1250 @SundayChen  

## 0.6.5

`2025-12-16`

- 🌟 Support downloading Java 25 and improve compatibility with the new game version `26.1-snapshot-1`. #1213 @UNIkeEN
- 🛠 Modify launcher config deserialization rules to improve forward compatibility.  @UNIkeEN 
- 🇫🇷 Update French translations for the launcher UI. #1210 @LiulianQWQ001 @HsxMark 
   
## 0.6.4

`2025-12-15`

- 🌟 Support toggling the data source for the Discover page. #1176 @Dainsleif233 @UNIkeEN
- 🌟 Add tooltips in certain interfaces to help users understand the new Minecraft versioning system. #1197 @UNIkeEN
- 🌟 Support opening the raw log file directly from the game log window. #1206 @baiyuansjtu
- 🐛 Fix the issue where the dependencies modal exceeded the window height and could not scroll when many mods were present. #1146 @baiyuansjtu
- 💄 Refactor parts of the codebase for improved style and maintainability. #1195 @hbz114514
- 🇯🇵 Update Japanese translations for the launcher interface to fix display issues on specific pages. #1204 @LAR73
- 📦 Update the frontend dependency `next` to its patch version. #1199 @dependabot[bot]
- Workflow:  
   - Add a timeout to the release workflow to prevent blocking due to failed artifact uploads caused by network issues. #1196 @Minecrafter-Pythoner
  
## 0.6.3

`2025-12-07`

- 🌟 Support different sorting methods for the instance list, with the default being ascending by game version. #1179 @UNIkeEN
- 🐛 Fix the issue where the instance list did not update after deleting an instance. @UNIkeEN
- 🐛 Fix certain system shortcuts on macOS (such as `⌘`+`Q`), and block several Windows-specific shortcuts. #1175 @UNIkeEN
- 🐛 Fix missing or incorrect toast texts and setting item descriptions. #1191 @Reqwey @UNIkeEN
- 🐛 Fix the failure to create new offline players on Linux. #1191 @Reqwey
- 🛠 Ensure that when the instance list or account list is not empty, at least one item is automatically selected. #1174 @UNIkeEN
- 🛠 Update related logic to support the new Minecraft versioning system. #1187 @UNIkeEN
- 🛠 Hide certain server information (such as direct-connect records) in the instance server list. #1189 @no6rainer
- 💄 Refactor parts of the codebase for better code style and maintainability. @UNIkeEN
- 📦 Update the frontend dependency `next` to its patch version. #1182 #1183 @dependabot[bot]
  
## 0.6.2

`2025-11-26`

- 🐛 Fix and refactor the logic for querying game server status, now supporting displaying an 'unknown player' count. #1061 #1157 @pynickle @UNIkeEN  
- 🐛 Fix the client manifest JSON format issue when creating a modded instance. #1129 @Reqwey  
- 🐛 Fix the issue where Mojang Java runtime downloaded by SJMCL on macOS lacked execution permissions. #1154 @UNIkeEN  
- 🐛 Fix display issues in the resource download modal and the mod list. #1160 @1357310795  
- 🛠 Provide more complete crash reports, including the game's native crash report files. #1121 @no6rainer  
- 🛠 Update error messages shown during Microsoft account login to cover more scenarios. @HsxMark @Reqwey  
- 💄 Refactor parts of the codebase for better style and maintainability. @UNIkeEN  
- 📦 Update the frontend dependency `js-yaml` to its patch version. #1153 @dependabot[bot]

## 0.6.1

`2025-11-15`

- 🌟 Support requesting microphone and camera permissions for mods on macOS. #1144 @UNIkeEN  
- 🐛 Fix an issue where Minecraft accounts could not log in in certain cases. #1135 @Reqwey

## 0.6.0

`2025-11-9`

- **🔥 Support changing custom skins for offline accounts from local files. #1084** @Reqwey  
- 🌟 Automatically clean up older launcher log files. #1114 @UNIkeEN  
- 🐛 Fix issue where the NeoForge loader could not be detected in certain cases. #1118 @xunying123  
- 🐛 Fix issue where downloading the Forge loader could fail when installing modpacks under specific conditions. #1120 @Reqwey  
- 🐛 Fix serialization issues when creating or modifying client manifest JSON files. #1127 @Reqwey  
- 🐛 Fix display issue of category tabs in the resource download modal. #1132 @1357310795  
- ⚡️ Improve performance of retrieving Simplified Chinese translations for instance mod lists and refactor the related caching mechanism. #1106 @Reqwey  
- ⚡️ Support checking account feature availability from multiple sources to improve user experience in mainland China. #1110 @UNIkeEN  
- ⚡️ Improve loading speed of instance mod lists and resource pack lists. #1131 @Reqwey  
- 💄 Refactor parts of the codebase for better style and maintainability. @Reqwey @ToolmanP @UNIkeEN  
- 🇯🇵 Update Japanese translations of the launcher interface locales. #1124 @LAR73  
- 📦 Mark the launcher category as 'Game'. #1128 @hebingchang  
- Workflow:  
   - Update Rust dependency version to 1.91.0 due to the introduction of new `std` features. @UNIkeEN  

## 0.5.1

`2025-10-27`

- 🐛 Do not display non-existent world difficulty options for game instances of version 14w02a and earlier. #1086 @pynickle  
- 🐛 Fix issue where GitHub links inside the changelog in the check update modal could become invalid in certain cases. #1096 @baiyuansjtu 
- 🐛 Fix incorrect display style of mod names in the instance mod list page. @UNIkeEN  
- ⚡️ Improve performance when deleting instances. #1092 @pynickle  
- 🛠 Adjust the display style of the change loader modal when no mod loader is installed. #1107 @Reqwey  
- Workflow:  
   - Add a new workflow to automatically upload releases to AUR (Arch User Repository). #1062 @KodateMitsuru  

## 0.5.0

`2025-10-20`

- **🔥 Support changing or updating the mod loader of an existing instance. #943 #1083 #1085** @xunying123 @baiyuansjtu @UNIkeEN
- **🔥 Support importing and installing MultiMC-format modpacks. #1040** @pynickle
- **🔥 Add a new logging system for the launcher itself. #1077 #1079 #1080** @ToolmanP @UNIkeEN
- 🌟 Automatically detect more versions of Java from the Windows registry. #1031 @pynickle @UNIkeEN
- 🌟 Add a modal for manually entering Java paths, improving usability for macOS and Linux users. #1074 @UNIkeEN @DragonRock37
- 🐛 Fix visual issue in the game version list within the create instance modal. #948 @Reqwey
- 🐛 Fix issue where the keyboard shortcut for opening the aggregated search modal did not work. #1081 @UNIkeEN
- 🛠 The launcher changelog will now prioritize displaying Chinese when using the Chinese UI. #1070 @pynickle
- 🛠 Optimize the display of the resource search modal and the resource version list. #1087 @SundayChen
- Workflow:
   - Fix issue in the Traditional Chinese auto-translation script. #1044 @HsxMark
   - Remove deprecated frontend linting commands and unify with those recommended in the contributing guideline. #1069 @OrzMiku

## 0.4.4

`2025-10-13`

- 🌟 Support downloading and detecting the NeoForge loader for game version 25w14craftmine. #1033 @pynickle @UNIkeEN
- 🌟 Display the most relevant popular online resource results in the global search modal for quick access. #1049 @SundayChen
- 🌟 Improve rendering of Minecraft colored text, enhancing readability in light mode. #1065 @UNIkeEN @funkthesky-ops @RobertZhang0901
- 🐛 Fix issue where imported instances from other launchers failed to start due to duplicate libraries. #1039 @ModistAndrew @UNIkeEN
- 🐛 Fix potential security issue when importing modpacks to prevent malicious attacks. #1043 @hans362
- 🐛 Fix issue where 'Continue Last Play' failed to work on 1.21.x game versions. #1057 @pynickle
- 🐛 Fix incorrect frontend display of download task names when retrying. #1060 @pynickle
- 🛠 Adjust and optimize the entry display order on the global search modal. #1049 @SundayChen
- 🛠 Adjust and optimize the layout of the launcher's initial loading screen. #1056 @HsxMark

## 0.4.3

`2025-10-6`

- 🌟 Support automatic dimming of the launcher background image in dark mode. #983 @UNIkeEN
- 🌟 Optimize Java scanning logic on Windows, adding more search locations. #1021 #1029 @UNIkeEN @pynickle
- 🌟 Optimize Traditional Chinese Minecraft Wiki links. #1027 @pynickle
- 🐛 Fix issue where 'Quick Singleplayer' failed to work on 1.21.x game versions. #980 @pynickle
- 🐛 Fix long text display issues in the mod list, mod info modal, and launcher settings page. #984 #997 @1357310795
- 🐛 Fix incorrect Minecraft Wiki links for some game versions. #994 @pynickle
- 🐛 Fix frontend parsing issue when instance names contain certain special characters. #1005 @pynickle
- 🐛 Fix text color issue in the mod update modal under dark mode. #1007 @pynickle
- 🐛 Fix issue where the server list on the details page did not refresh correctly after switching instances. #1012 @1357310795
- 🐛 Fix information recognition issues for special mods in the mod info and mod update modals. #1016 @SundayChen
- 🐛 Fix issue where the automatic language setting to Simplified Chinese failed on early game versions. #1019 @pynickle
- 🐛 Fix white screen issue on early macOS versions. #1023 @1357310795 @hans362
- 🐛 Fix incorrect MUA English website links in the Docs and Help pages. #1028 @pynickle
- 🐛 Fix potential failure of auto-update on Windows platform. #1038 @hans362 @1357310795
- 🐛 Fix failure to download Forge and NeoForge libraries when using BMCLAPI. #1042 @xunying123
- 🛠 Refactor the frontend instance data caching module for better stability. #1012 @1357310795
- 🛠 Make downloading the Fabric API mod optional when installing Fabric. #1022 @Nova-Squ1 @UNIkeEN
- 🛠 Set game process priority earlier to apply it during the game startup phase. #1034 @pynickle
- Workflow:
   - Distribute unsigned macOS builds with warnings instead of failing the whole action when signing fails. #1010 @Minecrafter-Pythoner

## 0.4.2

`2025-09-30`

**This update provides important security updates. All users are strongly recommended to install it.**

- 🐛 Fix display issues in instance settings and resource list pages. #952 @1357310795
- 🐛 Fix the issue where some third-party authentication sources could not log in with a password. #956 @Reqwey
- 🐛 Fix text display issue on the launch screen when character names are too long. #957 @UNIkeEN
- 🐛 Optimize account storage format to avoid potential security issues. #962 @Reqwey @hans362
- 🐛 Fix display issue in the mod info modal and improve information display in resource version list. #964 @SundayChen @UNIkeEN
- 🐛 Fix the issue where version lists of some resources from Modrinth could not be displayed properly. #968 @SundayChen
- 🐛 Disable "check mod updates" button when the local mod list is empty. #977 @SundayChen
- 💄 Refactor part of the codebase to improve style and maintainability. #935 #964 @baiyuansjtu @SundayChen
- Docs:
   - Update additional terms of the open source license. #960 @ff98sha

## 0.4.1

`2025-09-27`

- 🐛 Fix the issue where the Java page cannot load properly. @UNIkeEN

## 0.4.0

`2025-09-27`

- **🔥 Support auto-update of the launcher itself. #918 #934** @UNIkeEN @hans362
- **🔥 Support downloading multiple versions of Java runtime from Mojang source. #926** @Nova-Squ1 @UNIkeEN
- 🌟 Add one-click action in settings page to reveal and edit the raw JSON config file in file explorer. #928 @UNIkeEN
- 🌟 Complete the logic for advanced game launch options. #929 @xunying123
- 🐛 Fix missing close button in mod info modal. #921 @SundayChen
- 🐛 Fix routing error when switching between instance detail pages. #942 @UNIkeEN
- 🐛 Fix text overflow issue in instance detail, resource download and other pages under specific scenarios. #950 @1357310795
- ⚡️ Avoid redundant version number fetching logic during main process startup. #937 @ModistAndrew
- 📦 Remove unused Microsoft client secret environment variable. #949 @Reqwey
- Web & Docs:
   - Update the additional terms of the open source license. #945 @UNIkeEN @ff98sha
   - Add download pages for latest and historical versions on the website. @itray25 @xunying123
- Workflow:
   - Fix missing `rustfmt` component and `i686-pc-windows-msvc` target in build workflow. @UNIkeEN

## 0.3.3

`2025-09-21`

- 🌟 Support automatic detection of the Java runtime downloaded by PCL. #916 @Nova-Squ1
- 🐛 Fix crash when the configured download cache directory has no write permission. #913 @Nova-Squ1
- 💄 Refactor code for better style and improved maintainability. #908 @w1049
- 🛠 The mod list no longer shows unpackaged mods in non-development mode. #915 @UNIkeEN

## 0.3.2

`2025-09-17`

- 🌟 Add zh-Hans translation for local mod names and resource descriptions. #888 @SundayChen  
- 🌟 Support detection of mod loaders in instances created by PCL. #889 @xunying123  
- 🌟 Support deleting local mods in the mod list page. #895 @KiloxGo  
- 🌟 Add screenshot sharing feature on macOS, providing an experience similar to Finder. #903 @UNIkeEN  
- 🌟 When the launcher language is zh-Hans, allow skipping accessibility options and automatically set the instance language after creation. #907 @UNIkeEN  
- 🐛 Fix issue where canceling player selection when logging into third-party authentication sources made it impossible to add players again. #892 @Reqwey  
- 🐛 Fix issue where operations such as refreshing the instance list were not triggered after completing download tasks with retries. #893 @Reqwey  
- 🐛 Fix issue of incomplete downloads of legacy Forge libraries. #896 @Reqwey  
- 🐛 Fix issue where access tokens in launch commands were not masked when exporting crash reports. #910 @Reqwey  
- 🛠 The default file name of downloaded mod resources now includes possible zh-Hans translations. #888 @SundayChen  
- 🛠 Editable fields such as instance settings now auto-save when losing focus. #888 @SundayChen  
- 📦 Adjust the default game directory in development mode to be alongside the build artifacts. 

## 0.3.1

`2025-09-13`

- 🐛 Fix issue of possible incompleteness in device authorization response and account profile during the login flow. #875 @Reqwey
- 🐛 Fix issue of incomplete player information when logging in to third-party authentication sources through OAuth (Ygg Connect proposal). #882 @Reqwey
- 🐛 Fix the issue of possible invalid access token when logging in to third-party authentication sources with email and password. #885 @Reqwey
- 🛠 Refactor system utility functions into a service class. #883 @baiyuansjtu
- 📦 Use the new built-in background image of the SJTU east gate. @UNIkeEN @GNWork
- Workflow:
   - Auto upload release artifacts to the SJMC server. #880 @Minecrafter-Pythoner @hans362

## 0.3.0

`2025-09-05`

- 🔥 **Add mod name's zh-Hans translation on the download page, support zh-Hans search queries. #851** @SundayChen @UNIkeEN
- 🌟 Add zh-Hans translation for resource descriptions. #851 @SundayChen
- 🌟 Support external link to the MCMod page from the mod info modal. #851 @SundayChen
- 🌟 Support the Windows Arm64 platform. #867 @Minecrafter-Pythoner
- 🐛 Fix issue of token refreshing in config synchronization. #852 @Nova-Squ1
- 🐛 FIx issue of duplicate launch arguments caused by retrying mod loader downloads. #860 @Reqwey
- 📦 Update the dependency `next` to the latest version. #869 @dependabot[bot]
- Workflow:
   - Synchronize the `npm` and `pnpm` lock files of frontend. #861 #862 @pangbo13 @Minecrafter-Pythoner

## 0.2.0

`2025-08-22`

- 🔥 **Support import and install modpacks. #792** @Reqwey @UNIkeEN 
- 🔥 **Auto-download the Fabric API mod when creating an instance with Fabric. #844** @SundayChen
- 🌟 Support launching the game directly into a save (quick singleplayer). #788 @baiyuansjtu 
- 🌟 Support launching the older version game directly into a server (quick multiplayer). @UNIkeEN  
- 🌟 Add prompt for required dependencies when downloading mods. #794 @SundayChen
- 🌟 Add BellSoft vendor support in Java download modal. #806 @baiyuansjtu 
- 🌟 Add a simple feature tour for new users. #821 @UNIkeEN
- 🌟 Add more crash analysis match according to the crashmc website. #826 @itray25 
- 🌟 Optimize UI/UX in creating instances, mod updating and resource downloading. @itray25 @SundayChen 
- 🐛 Fix issue of filtering wrong version in resource download modal, fallback to all versions. #790 @SundayChen 
- 🐛 Fix launch error due to duplicated classpath. @Reqwey 
- 🐛 Fix quick routing error of the launch button due to missing encoded instance ID. #795 @UNIkeEN 
- 🐛 Fix sorting error in screenshot and world list page, auto-refresh screenshots when the page is mounted. @UNIkeEN
- 🐛 Fix error in recording playtime. #815 @UNIkeEN 
- 🐛 Fix issue where custom game window title had no effect on Windows. #827 @ModistAndrew 
- 🐛 Fix issue of failing to join a server due to an outdated account access token. #846 @Reqwey
- ⚡️ Avoid unnecessary fallback cache fetching in version comparisons. #799 @UNIkeEN
- ⚡️ Use futures to concurrently speed up game file validation. #819 #836 @xunying123
- 💄 Refactor code for better style and improved maintainability.
- 📦 Use the newly designed volume icon for DMG installer. @Neuteria 
- 📦 Update Tauri core dependencies and plugins.
- Workflow:
   - Fix version string in nightly release workflow. #791 @Minecrafter-Pythoner 
   - Generate changelog draft from commit messages to release note. #793 @pangbo13 
   - Add permissions to GitHub Actions workflow files. #817 @Minecrafter-Pythoner 

## 0.1.1

`2025-08-01`

- 🌟 Add support for HMCL's custom JVM argument `primary_jar_name`. #756 @Reqwey  
- 🌟 Include the full launch command in the exported crash report. #775 @UNIkeEN  
- 🌟 Add a quick link on the launch page to directly access instance settings. #777 @UNIkeEN  
- 🐛 Fix connection failure when searching CurseForge resources. 
- 🐛 Fix routing errors and instance summary retrieval failure after deleting an instance. #758 @UNIkeEN  
- 🐛 Fix error window appearing when a launch is manually cancelled. #761 @Reqwey  
- 🐛 Fix text wrapping issue in the instance basic info section. #766 @UNIkeEN  
- 🐛 Fix Java list not refreshing before each game launch. #772 @UNIkeEN  
- 🐛 Fix background image cache not updating when uploading files with the same name. #776 @baiyuansjtu  
- 🐛 Fix incorrect working directory in the launch command. #778 @xunying123  
- 🐛 Fix UX issues in resource downloading; matching versions will now auto-expand. #783 @UNIkeEN  
- 🛠 Move game log files to a dedicated cache folder. #765 @UNIkeEN  
- 🛠 In portable distributions, launcher configuration files and predefined game directories now reside in the current directory. #779 @UNIkeEN
