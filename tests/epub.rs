//! EPUB：生成样本的容器结构（v0.3.0 Phase 1）；读取见下面各节（Phase 2 起）。

use std::io::Read;

use engine_txt::samples::{self, Sample, epub};
use engine_txt::{Format, PageSource};

fn epub_samples() -> Vec<Sample> {
    samples::generate()
        .into_iter()
        .filter(|s| engine_txt::detect(Some(s.name), &s.bytes) == Ok(Format::Epub))
        .collect()
}

fn get(name: &str) -> Sample {
    epub_samples()
        .into_iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("没有样本 {name}"))
}

fn archive(bytes: &[u8]) -> zip::ZipArchive<std::io::Cursor<&[u8]>> {
    zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("压缩包")
}

fn entry(bytes: &[u8], name: &str) -> Option<String> {
    let mut z = archive(bytes);
    let mut f = z.by_name(name).ok()?;
    let mut s = String::new();
    f.read_to_string(&mut s).ok()?;
    Some(s)
}

#[test]
fn every_epub_sample_is_there() {
    let names: Vec<&str> = epub_samples().iter().map(|s| s.name).collect();
    for want in [
        "wealth-en-epub3.epub",
        "wealth-en-epub2-split.epub",
        "wealth-zh-epub2.epub",
        "ncx-pagelist.epub",
        "anchors.epub",
        "font-obfuscation.epub",
        "sniff-epub",
        "encrypted.epub",
        "broken.epub",
        "no-container.epub",
        "empty-spine.epub",
    ] {
        assert!(names.contains(&want), "少了 {want}");
    }
}

#[test]
fn containers_follow_the_epub_rules() {
    for s in epub_samples() {
        if s.name == "broken.epub" {
            assert!(zip::ZipArchive::new(std::io::Cursor::new(&s.bytes[..])).is_err());
            continue;
        }
        // 第一项是不压缩的 mimetype，按开头就认得出
        assert_eq!(&s.bytes[30..38], b"mimetype", "{}", s.name);
        let mut z = archive(&s.bytes);
        let first = z.by_index(0).unwrap();
        assert_eq!(first.name().unwrap(), "mimetype", "{}", s.name);
        assert_eq!(first.compression(), zip::CompressionMethod::Stored);
        drop(first);
        assert_eq!(
            entry(&s.bytes, "mimetype").as_deref(),
            Some("application/epub+zip")
        );
        if s.name != "no-container.epub" {
            assert!(
                entry(&s.bytes, "META-INF/container.xml").is_some(),
                "{}",
                s.name
            );
        }
    }
}

#[test]
fn page_tables_are_where_the_expectation_says() {
    let has = |name: &str, file: &str| entry(&get(name).bytes, file);
    assert_eq!(
        get("wealth-en-epub3.epub").expect.page_source,
        Some(PageSource::Nav)
    );
    assert!(
        has("wealth-en-epub3.epub", "OEBPS/nav.xhtml")
            .unwrap()
            .contains("epub:type=\"page-list\"")
    );
    let pm = has("wealth-en-epub2-split.epub", "OEBPS/page-map.xml").unwrap();
    // 页码表写拆分之前的文件名，正文是拆过的
    assert!(pm.contains("href=\"book1.html#page_101\""));
    assert!(has("wealth-en-epub2-split.epub", "OEBPS/book1_split_001.html").is_some());
    assert!(
        has("ncx-pagelist.epub", "OEBPS/toc.ncx")
            .unwrap()
            .contains("<pageList>")
    );
    let c1 = has("anchors.epub", "OEBPS/c1.xhtml").unwrap();
    assert!(c1.contains("id=\"page1\"") && c1.contains("id=\"page-2\""));
    assert_eq!(
        get("anchors.epub").expect.page_source,
        Some(PageSource::Anchors)
    );
    assert_eq!(get("wealth-zh-epub2.epub").expect.page_source, None);
}

#[test]
fn encryption_marks_fonts_or_content() {
    let fonts = entry(
        &get("font-obfuscation.epub").bytes,
        "META-INF/encryption.xml",
    )
    .unwrap();
    assert!(fonts.contains("http://www.idpf.org/2008/embedding"));
    assert!(fonts.contains("http://ns.adobe.com/pdf/enc#RC"));
    assert!(!fonts.contains(".xhtml"));
    let drm = get("encrypted.epub");
    assert_eq!(drm.expect.error, Some("drm"));
    let enc = entry(&drm.bytes, "META-INF/encryption.xml").unwrap();
    assert!(enc.contains("aes128-cbc") && enc.contains("OEBPS/c1.xhtml"));
}

#[test]
fn english_sample_keeps_pith_paragraphing() {
    let (title, chapters) = epub::en_chapters();
    assert!(title.contains("PRODUCTIVE POWERS OF LABOUR"), "{title}");
    let counts: Vec<usize> = chapters.iter().map(|c| c.paragraphs.len()).collect();
    assert_eq!(counts, [11, 5, 8]);
    assert_eq!(epub::roman(14), "XIV");
    // 拆分版的正文文件和 EPUB 3 版一样多
    let count = |name: &str| {
        let bytes = get(name).bytes;
        let z = archive(&bytes);
        z.file_names()
            .filter(|n| n.as_ref().unwrap().ends_with("html"))
            .count()
    };
    assert_eq!(
        count("wealth-en-epub3.epub"),
        count("wealth-en-epub2-split.epub") + 1
    );
    let bare = epub::without_mimetype();
    assert_eq!(
        archive(&bare).by_index(0).unwrap().name().unwrap(),
        "META-INF/container.xml"
    );
}
