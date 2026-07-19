# korabley-steam2lgc

将 Steam 下载的《Мир кораблей》客户端转换为可由 Lesta Game Center 导入和管理的客户端。

程序只支持 Windows。它会从 `MK.RU.PRODUCTION` 当前最新的 `locale`
分包中远程提取 LGC 核心 DLL，从本机 Lesta Game Center 获取
`lgc_api.exe`，生成必要的 XML，然后在备份原文件后覆盖 Steam 客户端。

## 使用

```powershell
cargo run --release -- "D:\Games\KorabliFromSteam"
```

默认使用 Mir Korabley 转换流程，也可以显式指定：

```powershell
korabley-steam2lgc.exe --game mk "D:\Games\KorabliFromSteam"
```

`--game wows` 已作为 World of Warships 的预留入口，目前会提示该流程尚未实现。

如果无法自动定位 Lesta Game Center：

```powershell
korabley-steam2lgc.exe "D:\Games\KorabliFromSteam" `
  --lgc-dir "C:\ProgramData\Lesta\GameCenter"
```

当 Steam 客户端没有任何 build 与 LGC 最新归档匹配时，程序会警告并询问是否
仅安装根目录文件。自动化调用可使用 `--force-no-build` 接受此行为。

备份保存在游戏目录的 `.steam2lgc-backup\<时间戳>` 下。
