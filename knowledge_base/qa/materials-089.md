# 0.8.9 发行文件与依赖包核对

[本次摘要](materials-089.json)和[随包清单](port-089/preview-inventory.json)一起使用。前者记录依赖归档和启动器内部核验，后者列出版本、上游地址、声明、各源文件摘要与素材实现位置。本次是对原六包的只读补充。未修改发行文件，未签发商业许可或放行结论。

## 从成品核对

读取两个固定 SHA-256 的游戏包和源码包。游戏内的项目许可与源码包相同，源码清单逐项摘要和合并摘要与构建清单一致。未启动可执行文件。

| 项目 | 观测 |
|---|---|
| Engine.exe | 与原清单一致。核对目标平台清单内的 70 个 crate 归档摘要与 Cargo.lock，逐个从归档读取根目录声明 |
| Soulwild.exe | 内嵌清单版本为 0.8.9-preview。外层可执行代码节 .text 与 .CLR_UEF 的内容分别与本机 .NET 8.0.21 singlefilehost.exe 对应节一致 |
| .NET Core 与 Windows Desktop | 165 项与 280 项分别与原 NuGet 归档内容逐字节相同 |
| WebView2 SDK | 4 项匹配 1.0.3650.58。Core 与 WinForms 两个程序集，另有两个路径的同一份 WebView2Loader.dll。Core 在 SDK 中有两个相同的候选路径，核对按包归属计数 |
| 项目自身 | Soulwild.dll、Soulwild.deps.json 与 Soulwild.runtimeconfig.json 共 3 项。以上合计覆盖 452 项。依赖清单中的 ILLink.Tasks 没有运行时文件 |
| ThirdParty.txt | 133 份正文与原依赖包中的声明相同。比较时统一了换行及段落首尾空白，所有分段均被核对 |
| 画面、声音和文字 | 源码包中界面文件 5 份，摘要见本次记录。像素绘制、Web Audio 合成、故事与翻译、数图和字体引用见随包清单 assets 部分 |

三份 NuGet 原始包的 SHA-512 分别与本地缓存的 .sha512 文件一致。另核对了 SDK 的 .nupkg.metadata 中的 contentHash 与 packages.lock.json 的两处记录。这两项分别记录，未将缓存中的 contentHash 当作整个归档的 SHA-512。

## 离线复查

在含有该次构建依赖缓存和 .NET 8.0.21 Windows x64 主机包的工作区运行 `python -B tests/materials_089.py`。依赖缺失时直接失败，不发起下载。可通过 payloadMapSha256 对照 452 项的路径、候选来源和内容摘要。另见[进程网络采样](offline-089.md)。

**待人工复核**　上述核对只确认与本机材料一致。尚未独立确认依赖发布方签名、Rust 最终链接的逐项内容、项目贡献者的权利链、素材来源及发行范围、字体使用与商标、第三方声明的充分性。系统 WebView2 Runtime 不在归档里。签名、干净机器安装、实际分发与更新回退仍须单独验收。
