# engine-txt

Peck、Pith、Pomelo 共用的纯文本引擎（Rust 库）：读 txt（猜编码，GBK、Big5 不乱码）、Markdown、EPUB、RTF、字幕 srt / vtt，交回带位置的文字、目录和元数据，并提供统一的 `txt_find`。只读不写；本机的 HTML 文件交给 engine-web。

> 现在是 **v0.2.0**（tag `v0.2.0`）：能读 txt、Markdown、字幕、RTF（macOS），按范围读一段，统一的 `txt_find`，给 Agent 的工具包和命令行。下一步 v0.3.0 EPUB。进度见 `ROADMAP.md`，交接见 `HANDOFF.md`，设计见 `docs/design.md`。

## 现在能用的

```rust
use engine_txt::{Options, Span, READ_CHARS};

let doc = engine_txt::open("笔记.md", &Options::default())?;
doc.meta.encoding;            // GBK（猜的）、Big5、UTF-16LE（有 BOM）……
doc.outline;                  // 标题树
for unit in &doc.units {
    println!("{}：{}", unit.loc.label(), unit.text);   // 第一章 › 一、背景，第 3 段（第 40 行）：……
}
let e = doc.read(Some(&Span::section("一、背景")), READ_CHARS)?;   // 读一节；e.next 是接着读的范围
let d = engine_txt::decode(&bytes, None)?;             // 只要解码
engine_txt::detect(Some("page.html"), &bytes);       // Err(OtherEngine(Html))：交给 engine-web
```

- **txt 和别的文字文件**（`.log`、`.json`、`.py`、没扩展名的……，`decisions/0003`）：编码识别（指定 → BOM → 没有 BOM 的 UTF-16 → 合法 UTF-8、ISO-2022-JP、HZ → XML 声明 → 猜 GBK、Big5、Shift_JIS 等），统一换行；空行分段，没有空行的按段首缩进分段，超过 2000 字切开；位置是行号。
- **Markdown**：最外层的块各一个单元（列表按项），位置是标题路径 + 本节第几段 + 起止行；front matter 放元数据；标题建成目录。
- **字幕** srt、vtt：一条一个单元，位置是第几条 + 起止时间；去掉样式标记，`<v 说话人>` 写成「说话人：」。
- **RTF**（macOS）：借系统 `textutil` 读文字，照 txt 分段。
- **读一段**：按行（可从一行中间起）、按节（标题路径或目录序号）、按字幕条、按时间；太长截在单元边上，`next` 直接是下一次的参数。
- **转交**：HTML、PDF、Word、表格（含 CSV）、幻灯片、图片报 `other_engine`，指到对应引擎的工具。
- **find**：`engine_txt::find`（engine-core 的统一 find：简繁、全角半角、断词、换行拆开的中文词都能找到，整句找不到按词找；Markdown 去掉行内标记再比）。
- **工具包**：`txt_info`、`txt_outline`、`txt_read`、`txt_find`（清单在 `tools/`，`engine_txt::tools::toolkit()`），接线见 `docs/toolkit.md`；命令行 `engine-txt tools | describe | call`。

```bash
cargo run --bin engine-txt -- call txt_find '{"file":"小说.txt","query":"林黛玉"}'
```

## 还没做的

- **EPUB**（v0.3）：目录、页码表、段落和段内分页点、注释引用；位置是章、段落号、纸书页码。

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

```bash
cargo run --example samples --features samples
```

```bash
ENGINE_TXT_LOCAL=$PWD/local cargo test --features samples --test real_files --test legacy -- --nocapture
```

第二条把生成样本写进 `samples/out/`；第三条读 `local/` 下的真实副本（不进 Git），没有就跳过。

规则见 `CLAUDE.md`（Codex 读 `AGENTS.md`，是同一份）。
