use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use lol_html::{element, rewrite_str, RewriteStrSettings};
use regex::{Captures, Regex};
use time::{format_description::well_known::Rfc2822, OffsetDateTime};

fn copy_fixture(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let target = destination.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_fixture(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn read_output(root: &Path, dir: &Path, files: &mut BTreeMap<String, String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            read_output(root, &path, files);
        } else {
            let relative = path
                .strip_prefix(root)
                .unwrap()
                .to_str()
                .unwrap()
                .replace('\\', "/");
            let contents = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
            files.insert(relative.clone(), normalize(&relative, &contents));
        }
    }
}

// Attribute order is unspecified by scraper. Leave text, comments, element
// order, and whitespace (including pre/textarea contents) intact.
fn normalize_html(html: &str) -> String {
    let settings = RewriteStrSettings::new().append_element_content_handler(element!("*", |el| {
        let mut attributes: Vec<_> = el
            .attributes()
            .iter()
            .map(|attribute| (attribute.name(), attribute.value()))
            .collect();
        attributes.sort();
        for (name, _) in &attributes {
            el.remove_attribute(name);
        }
        for (name, value) in attributes {
            el.set_attribute(&name, &value)?;
        }
        Ok(())
    }));
    rewrite_str(html, settings).expect("fixture HTML can be normalized")
}

fn normalize(path: &str, contents: &str) -> String {
    if path.ends_with(".html") {
        return normalize_html(contents);
    }
    if path == "feed.xml" {
        let build_date = Regex::new(r"<lastBuildDate>([^<]+)</lastBuildDate>").unwrap();
        let captures = build_date
            .captures(contents)
            .expect("feed has a build date");
        OffsetDateTime::parse(&captures[1], &Rfc2822).expect("feed build date is RFC 2822");
        let contents = build_date.replace(contents, "<lastBuildDate>BUILD_TIME</lastBuildDate>");
        let cdata = Regex::new(r"(?s)<!\[CDATA\[(.*?)\]\]>").unwrap();
        return cdata
            .replace_all(&contents, |captures: &Captures<'_>| {
                format!("<![CDATA[{}]]>", normalize_html(&captures[1]))
            })
            .into_owned();
    }
    contents.to_string()
}

#[test]
fn builds_the_expected_site() {
    let temporary = tempfile::tempdir().unwrap();
    let source = temporary.path().join("site");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/site");
    copy_fixture(&fixture, &source);

    let result = Command::new(env!("CARGO_BIN_EXE_cubata"))
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "build failed:\n{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let built = temporary.path().join("site-built");
    let mut files = BTreeMap::new();
    read_output(&built, &built, &mut files);
    let mut output = String::new();
    for (path, contents) in files {
        output.push_str(&format!("=== {path} ===\n{contents}"));
        if !output.ends_with('\n') {
            output.push('\n');
        }
    }
    insta::assert_snapshot!("basic_site", output);
}

#[test]
fn normalization_keeps_meaningful_html_differences() {
    assert_eq!(
        normalize_html("<a href=\"/about\" class=\"nav\">About</a>"),
        normalize_html("<a class=\"nav\" href=\"/about\">About</a>")
    );
    assert_ne!(
        normalize_html("<a href=\"/about\">About</a>"),
        normalize_html("<a href=\"/wrong\">About</a>")
    );
    assert_ne!(
        normalize_html("<pre>  code\n</pre>"),
        normalize_html("<pre>code\n</pre>")
    );
    assert_ne!(
        normalize_html("<p>First</p><p>Second</p>"),
        normalize_html("<p>Second</p><p>First</p>")
    );
}
