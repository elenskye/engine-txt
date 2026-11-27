# engine-txt

Peck、Pith、Pomelo 共用的纯文本引擎（Rust 库）：读 txt（猜编码，GBK、Big5 不乱码）、Markdown、EPUB、RTF、字幕 srt / vtt，交回带位置的文字、目录和元数据，并提供统一的 `txt_find`。只读不写；本机的 HTML 文件交给 engine-web。

> 现在是 **v0.1.0**：只有计划和骨架，还没有可用的接口。下一步 v0.2.0（txt、Markdown、字幕、RTF + 工具包和 find），之后 v0.3.0 EPUB。进度见 `ROADMAP.md`，交接见 `HANDOFF.md`，设计见 `docs/design.md`。

## 能做什么（计划）

- **txt**：编码识别（BOM → UTF-8 → 无 BOM 的 UTF-16 → 猜 GBK、Big5 等），按空行分段，位置是行号。
- **Markdown**：标题路径、本节第几段、front matter、代码块、表格、目录。
- **EPUB**（v0.3）：目录、页码表、段落和段内分页点、注释引用；位置是章、段落号、纸书页码。
- **字幕**：srt、vtt，按序号或时间段取。
- **RTF**：Mac 上借系统 `textutil` 读文字。
- **工具包**：`txt_info`、`txt_outline`、`txt_read`、`txt_find`，从同一份清单出 Rust 接口、App 里的 Agent 工具和命令行（接线见 `docs/toolkit.md`）。

## App 怎么引用

钉住一个 tag：

```toml
[dependencies]
engine-txt = { git = "https://github.com/elenskye/engine-txt", tag = "v0.2.0" }
```

升级改 tag，回退改回上一个 tag。每版接口变化见 `CHANGELOG.md`。

## 开发

```bash
./scripts/check.sh
```

规则见 `CLAUDE.md`（Codex 读 `AGENTS.md`，是同一份）。
