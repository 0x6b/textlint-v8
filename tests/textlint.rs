use std::slice::from_ref;

use textlint_v8::{LintFix, Textlint, third_party_notices};

#[test]
fn reports_standalone_and_preset_rules() {
    let mut textlint = Textlint::new().unwrap();
    let result = textlint
        .lint(
            "# 1. “見出し” 😀\n\n*強調*\n\n---\n\n## 次\n\n- 1. 箇書き\n\n特殊　空白\n\n無効な制御文字\u{b}\n\n革命的な技術です。\n\nバッチ処理が走ります。\n\nこれは見ることができないわけではない。\n",
            "sample.md",
        )
        .unwrap();
    let ids: Vec<_> = result
        .messages
        .iter()
        .map(|message| message.rule_id.as_str())
        .collect();

    assert!(ids.contains(&"@0x6b/no-emoji"));
    assert!(ids.contains(&"@0x6b/no-emphasis"));
    assert!(ids.contains(&"@0x6b/no-hr-before-heading"));
    assert!(ids.contains(&"@0x6b/no-numbered-headings-and-bullets"));
    assert!(ids.contains(&"@0x6b/no-smart-quotes"));
    assert!(ids.contains(&"@0x6b/normalize-whitespaces"));
    assert!(ids.contains(&"@textlint-ja/ai-writing/no-ai-hype-expressions"));
    assert!(ids.contains(&"@textlint-rule/no-invalid-control-character"));
    assert!(ids.contains(&"ai-words-ja/no-ai-words"));
    assert!(ids.contains(&"ja-technical-writing/no-double-negative-ja"));
    let numbered_messages: Vec<_> = result
        .messages
        .iter()
        .filter(|message| message.rule_id == "@0x6b/no-numbered-headings-and-bullets")
        .collect();
    assert_eq!(numbered_messages.len(), 1);
    assert_eq!(numbered_messages[0].line, 9);

    let second_result = textlint
        .lint("試したが失敗したが、再試行した。", "second.md")
        .unwrap();
    let repeated_particle = second_result
        .messages
        .iter()
        .find(|message| {
            message.rule_id == "ja-technical-writing/no-doubled-conjunctive-particle-ga"
        })
        .unwrap();
    assert!(repeated_particle.fix.is_none());
}

#[test]
fn prefers_desumasu_in_lists() {
    let mut textlint = Textlint::new().unwrap();
    for (ending, expected_lines) in [("です。", vec![]), ("である。", vec![5])] {
        let markdown = format!("# 設定方法である\n\nこれが手順です。\n\n- これが手順{ending}\n");
        let result = textlint.lint(&markdown, "sample.md").unwrap();
        let lines: Vec<_> = result
            .messages
            .iter()
            .filter(|message| message.rule_id == "ja-technical-writing/no-mix-dearu-desumasu")
            .map(|message| message.line)
            .collect();
        assert_eq!(lines, expected_lines, "ending: {ending}");
    }
}

#[test]
fn applies_one_lint_fix_to_original_markdown() {
    let mut textlint = Textlint::new().unwrap();
    let mut markdown = String::from("😀 三回試します。");
    let result = textlint.lint(&markdown, "sample.md").unwrap();
    let diagnostic = result
        .messages
        .into_iter()
        .find(|message| message.rule_id == "ja-technical-writing/arabic-kanji-numbers")
        .unwrap();
    assert_eq!(diagnostic.range, [3, 4]);
    let LintFix { range, text } = diagnostic.fix.unwrap();
    assert_eq!(range, [3, 5]);

    let [start, end] = range.map(|offset| {
        let mut units = 0;
        markdown
            .char_indices()
            .map(|(byte, ch)| (byte, ch.len_utf16()))
            .chain([(markdown.len(), 0)])
            .find_map(|(byte, width)| {
                let boundary = (units == offset).then_some(byte);
                units += width;
                boundary
            })
            .unwrap()
    });
    markdown.replace_range(start..end, &text);
    assert_eq!(markdown, "😀 3回試します。");
}

#[test]
fn fixes_text_and_formats_results() {
    let mut textlint = Textlint::new().unwrap();
    let fixed = textlint.fix("特殊　空白", "sample.md").unwrap();

    assert_eq!(fixed.output, "特殊 空白");
    assert!(
        fixed
            .applying_messages
            .iter()
            .any(|message| message.rule_id == "@0x6b/normalize-whitespaces")
    );

    let diff = textlint
        .format_fix_results_with_color(from_ref(&fixed), "diff", false)
        .unwrap();
    assert!(diff.contains("- 特殊　空白"));
    assert!(diff.contains("+ 特殊 空白"));
    assert!(!diff.contains('\u{1b}'));

    let json = textlint.format_fix_results(&[fixed], "json").unwrap();
    assert!(json.contains("\"output\":\"特殊 空白\""));

    let lint = textlint.lint("本文 😀", "sample.md").unwrap();
    let pretty = textlint
        .format_lint_results_with_color(from_ref(&lint), "pretty-error", false)
        .unwrap();
    assert!(pretty.contains("本文 😀"));
    assert!(pretty.contains("@0x6b/no-emoji"));
    assert!(!pretty.contains('\u{1b}'));

    let stylish = textlint.format_lint_results(&[lint], "stylish").unwrap();
    assert!(stylish.contains("@0x6b/no-emoji"));
}

#[test]
fn embeds_third_party_notices() {
    let notices = third_party_notices();
    assert!(notices.contains("kuromojin 3.1.0 (MIT AND Apache-2.0)"));
    assert!(notices.contains("[kuromojin/src/analyzer/LICENSE-2.0.txt]"));
    assert!(notices.contains("Copyright 2014 Takuya Asano"));
    assert!(notices.contains("@textlint/kernel 16.1.4"));
    assert!(notices.contains("textlint-rule-preset-ai-words-ja 1.2.1"));
    assert_eq!(notices.matches("[README.md]\nMIT © 0x6b").count(), 6);
    assert!(notices.contains("Copyright (c) 2004 Shannon Moeller"));
    assert!(notices.contains("mecab-ipadic-2.7.0-20070801"));
    assert!(notices.contains("Copyright 2000, 2001, 2002, 2003 Nara Institute of Science"));
    assert!(notices.contains("Therefore, neither ICOT, the copyright holder"));
    if cfg!(any(
        all(
            target_os = "linux",
            target_env = "gnu",
            any(target_arch = "x86_64", target_arch = "aarch64")
        ),
        all(
            target_os = "windows",
            target_env = "msvc",
            any(target_arch = "x86_64", target_arch = "aarch64")
        ),
        all(target_os = "macos", target_arch = "aarch64")
    )) {
        assert!(notices.contains("RUSTY_V8 158.0.0 PREBUILT LICENSES AND NOTICES"));
        assert!(
            notices.contains("--- ICU ---\nhttps://chromium.googlesource.com/chromium/deps/icu/")
        );
    }
}
