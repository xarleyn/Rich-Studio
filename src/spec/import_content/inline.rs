use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use serde_json::{Value, json};

use crate::errors::ImportError;

use super::{invalid, string, text};

pub fn safe_link(value: &str) -> String {
    if value
        .chars()
        .any(|ch| ch <= '\u{20}' || ch == '\u{7f}' || ch == '\\')
    {
        return String::new();
    }
    if value.starts_with('#') {
        return value.to_owned();
    }
    if let Ok(url) = url::Url::parse(value) {
        if ["http", "https"].contains(&url.scheme())
            && url.host_str().is_some()
            && url.username().is_empty()
            && url.password().is_none()
            && value.contains("://")
        {
            return value.to_owned();
        }
        if ["mailto", "tel"].contains(&url.scheme()) && !url.path().is_empty() {
            return value.to_owned();
        }
    }
    String::new()
}

pub fn plain(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Array(items) => items.iter().map(plain).collect(),
        Value::Object(object) => object
            .get("text")
            .or_else(|| object.get("alternative_text"))
            .or_else(|| object.get("expression"))
            .map(plain)
            .unwrap_or_default(),
        _ => String::new(),
    }
}

pub(super) fn inline_kind(name: &str) -> Option<&'static str> {
    match name {
        "Bold" => Some("bold"),
        "Italic" => Some("italic"),
        "Underline" => Some("underline"),
        "Strike" => Some("strikethrough"),
        "Spoiler" => Some("spoiler"),
        "Fixed" => Some("code"),
        "Subscript" => Some("subscript"),
        "Superscript" => Some("superscript"),
        "Marked" => Some("marked"),
        _ => None,
    }
}

pub(super) fn tag(kind: &str) -> Option<&'static str> {
    match kind {
        "bold" => Some("b"),
        "italic" => Some("i"),
        "underline" => Some("u"),
        "strikethrough" => Some("s"),
        "spoiler" => Some("tg-spoiler"),
        "code" => Some("code"),
        "subscript" => Some("sub"),
        "superscript" => Some("sup"),
        "marked" => Some("mark"),
        _ => None,
    }
}

pub fn entities_text(
    text: &str,
    entities: &[Value],
    warnings: &mut Vec<String>,
) -> Result<Value, ImportError> {
    let spans = entity_spans(text, entities, warnings)?;
    Ok(rich_range(text, 0, text.len(), &spans, warnings))
}

type Span<'a> = (usize, usize, &'a Value);

fn entity_spans<'a>(
    text: &str,
    entities: &'a [Value],
    warnings: &mut Vec<String>,
) -> Result<Vec<Span<'a>>, ImportError> {
    if text.chars().count() > 100_000 || entities.len() > 2000 {
        return Err(invalid(
            "Слишком много текста или диапазонов форматирования для импорта.",
        ));
    }
    // Telegram offsets count UTF-16 units. Only scalar boundaries have a UTF-8 byte offset.
    let mut offsets = BTreeMap::new();
    let mut units = 0;
    for (byte, ch) in text.char_indices() {
        offsets.insert(units, byte);
        units += ch.len_utf16() as i64;
    }
    offsets.insert(units, text.len());
    let mut valid = Vec::new();
    for e in entities {
        let offset = e["offset"].as_i64().unwrap_or(-1);
        let length = e["length"].as_i64().unwrap_or(0);
        let end = offset.checked_add(length).unwrap_or(-1);
        if let (Some(&a), Some(&b)) = (offsets.get(&offset), offsets.get(&end))
            && a < b
        {
            valid.push((a, b, e));
        } else {
            warnings.push("Некорректный диапазон форматирования пропущен.".to_owned());
        }
    }
    valid.sort_by_key(|(a, b, _)| b - a);
    Ok(valid)
}

fn rich_range(
    text: &str,
    from: usize,
    to: usize,
    spans: &[Span<'_>],
    warnings: &mut Vec<String>,
) -> Value {
    let mut boundaries = BTreeSet::from([from, to]);
    for &(a, b, _) in spans {
        if a < to && b > from {
            boundaries.extend([a.max(from), b.min(to)]);
        }
    }
    let points = boundaries.into_iter().collect::<Vec<_>>();
    let mut out = Vec::new();
    for pair in points.windows(2) {
        let a = pair[0];
        let b = pair[1];
        let chunk = &text[a..b];
        let mut node = json!(chunk);
        for (start, end, e) in spans {
            if *start > a || *end < b {
                continue;
            }
            let kind = super::text(&e["type"]);
            match kind {
                "bold" | "italic" | "underline" | "strikethrough" | "spoiler" | "code" | "pre" => {
                    node = json!({"type":if kind=="pre"{"code"}else{kind},"text":node})
                }
                "text_link" | "url" => {
                    let url = if !super::text(&e["url"]).is_empty() {
                        string(&e["url"])
                    } else {
                        text[*start..*end].to_owned()
                    };
                    if !safe_link(&url).is_empty() {
                        node = json!({"type":"url","url":url,"text":node});
                    }
                }
                "custom_emoji" => {
                    node = json!({"type":"custom_emoji","custom_emoji_id":string(&e["custom_emoji_id"]),"alternative_text":chunk})
                }
                "mention" | "hashtag" | "cashtag" | "bot_command" | "email" | "phone_number" => {}
                _ => warnings.push(format!("Форматирование {kind} перенесено как текст.")),
            }
        }
        out.push(node);
    }
    if out.is_empty() {
        json!(&text[from..to])
    } else {
        json!(out)
    }
}

/// Import block entities separately so a folded quote can contain formatted paragraphs.
pub fn entities_blocks(
    text: &str,
    entities: &[Value],
    warnings: &mut Vec<String>,
) -> Result<Vec<Value>, ImportError> {
    let (mut blocks, inline): (Vec<_>, Vec<_>) = entity_spans(text, entities, warnings)?
        .into_iter()
        .partition(|(_, _, e)| {
            matches!(
                e["type"].as_str(),
                Some("pre" | "blockquote" | "expandable_blockquote")
            )
        });
    blocks.sort_by_key(|(a, b, _)| (*a, std::cmp::Reverse(*b)));
    let mut result = Vec::new();
    let mut cursor = 0;
    for (start, end, e) in blocks {
        if start < cursor {
            warnings.push("Вложенный блочный диапазон перенесён как текст.".into());
            continue;
        }
        result.extend(paragraphs(text, cursor, start, &inline, warnings));
        let block = if e["type"] == "pre" {
            let mut pre = json!({"type":"pre","text":&text[start..end]});
            if let Some(lang) = e["language"].as_str() {
                pre["language"] = json!(lang);
            }
            pre
        } else {
            json!({"type":e["type"], "blocks":paragraphs(text, start, end, &inline, warnings)})
        };
        result.push(block);
        cursor = end;
    }
    result.extend(paragraphs(text, cursor, text.len(), &inline, warnings));
    Ok(result)
}

fn paragraphs(
    text: &str,
    from: usize,
    to: usize,
    spans: &[Span<'_>],
    warnings: &mut Vec<String>,
) -> Vec<Value> {
    static BLANK: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"\n\s*\n").unwrap_or_else(|e| panic!("blank line: {e}"))
    });
    let mut start = from;
    let mut result = Vec::new();
    for (end, next) in BLANK
        .find_iter(&text[from..to])
        .map(|m| (from + m.start(), from + m.end()))
        .chain([(to, to)])
    {
        let raw = &text[start..end];
        let trimmed = raw.trim_matches('\n');
        if !trimmed.is_empty() {
            let a = end - raw.trim_start_matches('\n').len();
            let mut rich = rich_range(text, a, a + trimmed.len(), spans, warnings);
            if let Some([plain @ Value::String(_)]) = rich.as_array().map(Vec::as_slice) {
                rich = plain.clone();
            }
            result.push(json!({"type":"paragraph","text":rich}));
        }
        start = next;
    }
    result
}

pub fn escape_html(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn text_html(value: &Value) -> String {
    if let Some(value) = value.as_str() {
        return escape_html(value).replace('\n', "<br>");
    }
    if let Some(items) = value.as_array() {
        return items.iter().map(text_html).collect();
    }
    if !value.is_object() {
        return String::new();
    }
    let kind = text(&value["type"]);
    let content = text_html(&value["text"]);
    if let Some(tag) = tag(kind) {
        return format!("<{tag}>{content}</{tag}>");
    }
    match kind {
        "url" if !safe_link(text(&value["url"])).is_empty() => format!(
            "<a href=\"{}\">{content}</a>",
            escape_html(text(&value["url"]))
        ),
        "custom_emoji" => format!(
            "<tg-emoji emoji-id=\"{}\">{}</tg-emoji>",
            escape_html(&string(&value["custom_emoji_id"])),
            escape_html(text(&value["alternative_text"]))
        ),
        "mathematical_expression" => format!(
            "<tg-math>{}</tg-math>",
            escape_html(text(&value["expression"]))
        ),
        "anchor" => format!("<a name=\"{}\"></a>", escape_html(text(&value["name"]))),
        _ => {
            if content.is_empty() {
                escape_html(&plain(value))
            } else {
                content
            }
        }
    }
}
