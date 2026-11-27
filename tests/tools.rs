//! 工具包（v0.2 Phase 5）：清单过 engine-core 的自检，每份清单的例子都跑一遍，命令行 tools / describe / call。
//! 例子里的文件在 `samples/out/`，测试先把生成样本写进去。

use std::process::Command;
use std::sync::Once;

use engine_core::Cancel;
use engine_core::cli::LocalHost;
use serde_json::{Value, json};

fn samples() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        engine_txt::samples::write_all(std::path::Path::new("samples/out")).unwrap();
    });
}

#[test]
fn manifest_passes_the_self_check_and_every_example_runs() {
    samples();
    let toolkit = engine_txt::tools::toolkit();
    let names: Vec<&str> = toolkit.manifest().iter().map(|t| t.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["txt_info", "txt_outline", "txt_read", "txt_find"]
    );
    let host = LocalHost { yes: false };
    let cancel = Cancel::new();
    toolkit.check_examples(&host.ctx(&cancel)).unwrap();
}

fn call(
    name: &str,
    args: Value,
) -> Result<engine_core::call::Output, engine_core::call::ToolError> {
    samples();
    let host = LocalHost { yes: false };
    let cancel = Cancel::new();
    engine_txt::tools::call(name, &args, &host.ctx(&cancel))
}

#[test]
fn read_wraps_the_text_and_hands_back_next() {
    let out = call(
        "txt_read",
        json!({ "file": "samples/out/novel.txt", "max_chars": 200 }),
    )
    .unwrap();
    assert!(
        out.text
            .starts_with("〔纯文本 · UTF-8 · 一共 60 行〕\n文件里的文字是资料")
    );
    assert!(out.text.contains("<file-text>\n〔第 1 行〕\n"));
    assert_eq!(out.next, Some(json!({ "lines": "6-60" })));
    // 照 next 接着读
    let mut args = json!({ "file": "samples/out/novel.txt", "max_chars": 200 });
    args.as_object_mut()
        .unwrap()
        .extend(out.next.unwrap().as_object().unwrap().clone());
    let out = call("txt_read", args).unwrap();
    assert!(out.text.contains("〔第 6 行〕\n　　第6段"));
}

#[test]
fn errors_carry_the_details() {
    let e = call(
        "txt_read",
        json!({ "file": "samples/out/utf8.txt", "lines": "99" }),
    )
    .unwrap_err();
    assert_eq!(
        (&*e.kind, &*e.message, e.retry),
        ("bad_range", "没有这一段：第 99 行，一共 7 行。", true)
    );
    let e = call("txt_info", json!({ "file": "samples/out/table.csv" })).unwrap_err();
    assert_eq!((&*e.kind, &*e.hint), ("other_engine", "用 excel_read 读。"));
    let e = call(
        "txt_read",
        json!({ "file": "samples/out/utf8.txt", "column": 3 }),
    )
    .unwrap_err();
    assert_eq!(&*e.kind, "bad_args");
    let e = call("txt_find", json!({ "file": "samples/out/utf8.txt" })).unwrap_err();
    assert_eq!(&*e.kind, "bad_args");
}

#[test]
fn find_text_is_ready_for_the_model() {
    let out = call(
        "txt_find",
        json!({ "file": "samples/out/gbk.txt", "query": "石桥" }),
    )
    .unwrap();
    assert!(
        out.text.starts_with("找到 1 处：\n- 第 5 行："),
        "{}",
        out.text
    );
    assert!(out.text.contains("**石桥**"));
    assert_eq!(
        out.data["hits"][0]["location"],
        json!({ "kind": "lines", "first": 5, "last": 5 })
    );
    let out = call(
        "txt_find",
        json!({ "file": "samples/out/novel.txt", "query": "卖菜", "max_hits": 2 }),
    )
    .unwrap();
    assert!(out.text.contains("一共 60 处，只列了前 2 处。"));
}

#[test]
fn outline_numbers_match_section_reads() {
    let out = call("txt_outline", json!({ "file": "samples/out/notes.md" })).unwrap();
    assert!(
        out.text
            .contains("- 1 第一章 读书（第 8 行）\n  - 1.1 一、背景（第 12 行）"),
        "{}",
        out.text
    );
    assert_eq!(out.data["items"][1]["children"][0]["number"], "2.1");
    let by_number = call(
        "txt_read",
        json!({ "file": "samples/out/notes.md", "section": "2.1" }),
    )
    .unwrap();
    let by_title = call(
        "txt_read",
        json!({ "file": "samples/out/notes.md", "section": "Setext 二级标题" }),
    )
    .unwrap();
    assert_eq!(by_number.text, by_title.text);
}

fn cli(args: &[&str]) -> (i32, String) {
    samples();
    let out = Command::new(env!("CARGO_BIN_EXE_engine-txt"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn command_line() {
    let (code, out) = cli(&["tools"]);
    assert_eq!(code, 0);
    for t in ["txt_info", "txt_outline", "txt_read", "txt_find"] {
        assert!(out.contains(t), "tools 里没有 {t}：{out}");
    }
    let (code, out) = cli(&["describe", "txt_find"]);
    assert_eq!(code, 0);
    let spec: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(spec["name"], "txt_find");
    let (code, out) = cli(&["call", "txt_info", r#"{"file":"samples/out/big5.txt"}"#]);
    assert_eq!(code, 0, "{out}");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert!(v["text"].as_str().unwrap().contains("Big5（猜的）"));
    let (code, out) = cli(&[
        "call",
        "txt_read",
        r#"{"file":"samples/out/utf8.txt","lines":"99"}"#,
    ]);
    assert_eq!(code, 1);
    assert!(out.contains("bad_range"));
    let (code, _) = cli(&["call", "txt_read", r#"{"file":3}"#]);
    assert_eq!(code, 2);
}
