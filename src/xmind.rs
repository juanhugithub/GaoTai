use crate::models::{FileTreeNode, NodeSourceKind};
use serde_json::Value;
use std::io::Read;
use std::path::Path;
use zip::ZipArchive;

#[derive(Debug)]
pub enum XMindError {
    Io(std::io::Error),
    Zip(zip::result::ZipError),
    Json(serde_json::Error),
    Unsupported(String),
    InvalidMarkdown(String),
}

impl std::fmt::Display for XMindError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            XMindError::Io(error) => write!(f, "{}", error),
            XMindError::Zip(error) => write!(f, "{}", error),
            XMindError::Json(error) => write!(f, "{}", error),
            XMindError::Unsupported(message) => write!(f, "{}", message),
            XMindError::InvalidMarkdown(message) => write!(f, "{}", message),
        }
    }
}

impl std::error::Error for XMindError {}

impl From<std::io::Error> for XMindError {
    fn from(value: std::io::Error) -> Self {
        XMindError::Io(value)
    }
}

impl From<zip::result::ZipError> for XMindError {
    fn from(value: zip::result::ZipError) -> Self {
        XMindError::Zip(value)
    }
}

impl From<serde_json::Error> for XMindError {
    fn from(value: serde_json::Error) -> Self {
        XMindError::Json(value)
    }
}

pub fn parse_xmind_file(
    id_factory: &mut dyn FnMut(&str) -> String,
    path: &Path,
) -> Result<Vec<FileTreeNode>, XMindError> {
    let file = std::fs::File::open(path)?;
    let mut archive = ZipArchive::new(file)?;

    let content_name = if archive.file_names().any(|name| name == "content.json") {
        "content.json".to_owned()
    } else {
        archive
            .file_names()
            .find(|name| name.ends_with("/content.json"))
            .map(|value| value.to_owned())
            .ok_or_else(|| {
                XMindError::Unsupported("未找到现代 XMind 所需的 content.json".to_owned())
            })?
    };

    let mut json = String::new();
    archive.by_name(&content_name)?.read_to_string(&mut json)?;
    let value: Value = serde_json::from_str(&json)?;

    let sheets = value
        .as_array()
        .ok_or_else(|| XMindError::Unsupported("content.json 结构不符合预期".to_owned()))?;

    let mut nodes = Vec::new();
    for sheet in sheets {
        let Some(root_topic) = sheet.get("rootTopic") else {
            continue;
        };
        nodes.push(parse_topic(root_topic, "", id_factory)?);
    }

    if nodes.is_empty() {
        return Err(XMindError::Unsupported(
            "XMind 中没有可解析的主题结构".to_owned(),
        ));
    }

    Ok(nodes)
}

fn parse_topic(
    topic: &Value,
    parent_path: &str,
    id_factory: &mut dyn FnMut(&str) -> String,
) -> Result<FileTreeNode, XMindError> {
    let title = topic
        .get("title")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("未命名节点");

    let path = if parent_path.is_empty() {
        title.to_owned()
    } else {
        format!("{}/{}", parent_path, title)
    };

    let mut node = FileTreeNode::folder(
        id_factory("xmind"),
        title.to_owned(),
        path.clone(),
        NodeSourceKind::XMind,
    );

    if let Some(children_block) = topic.get("children") {
        if let Some(attached) = children_block.get("attached").and_then(Value::as_array) {
            for (index, child) in attached.iter().enumerate() {
                let mut parsed = parse_topic(child, &path, id_factory)?;
                parsed.sort_order = index as i32;
                node.children.push(parsed);
            }
        }
    }

    Ok(node)
}

pub fn export_tree_to_markdown(nodes: &[FileTreeNode]) -> String {
    let mut output = String::new();
    for node in nodes {
        write_markdown_node(&mut output, node, 0);
    }
    output
}

fn write_markdown_node(output: &mut String, node: &FileTreeNode, depth: usize) {
    let indent = "  ".repeat(depth);
    output.push_str(&format!("{}- {}\n", indent, node.name));
    for child in &node.children {
        write_markdown_node(output, child, depth + 1);
    }
}

pub fn import_markdown(
    id_factory: &mut dyn FnMut(&str) -> String,
    markdown: &str,
) -> Result<Vec<FileTreeNode>, XMindError> {
    let lines: Vec<&str> = markdown
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.trim().is_empty())
        .collect();

    if lines.is_empty() {
        return Err(XMindError::InvalidMarkdown("Markdown 内容为空".to_owned()));
    }

    let mut index = 0;
    parse_markdown_block(id_factory, &lines, &mut index, 0, "")
}

fn parse_markdown_block(
    id_factory: &mut dyn FnMut(&str) -> String,
    lines: &[&str],
    index: &mut usize,
    expected_depth: usize,
    parent_path: &str,
) -> Result<Vec<FileTreeNode>, XMindError> {
    let mut nodes = Vec::new();

    while *index < lines.len() {
        let (depth, title) = parse_markdown_line(lines[*index])?;
        if depth < expected_depth {
            break;
        }
        if depth > expected_depth {
            return Err(XMindError::InvalidMarkdown(
                "Markdown 缩进层级不连续".to_owned(),
            ));
        }

        let path = if parent_path.is_empty() {
            title.clone()
        } else {
            format!("{}/{}", parent_path, title)
        };

        let mut node = FileTreeNode::folder(
            id_factory("markdown"),
            title.clone(),
            path.clone(),
            NodeSourceKind::Markdown,
        );
        node.sort_order = nodes.len() as i32;
        *index += 1;

        if *index < lines.len() {
            let (next_depth, _) = parse_markdown_line(lines[*index])?;
            if next_depth > depth {
                node.children = parse_markdown_block(id_factory, lines, index, depth + 1, &path)?;
            }
        }

        nodes.push(node);
    }

    Ok(nodes)
}

fn parse_markdown_line(line: &str) -> Result<(usize, String), XMindError> {
    let indent = line.chars().take_while(|value| *value == ' ').count();
    let depth = indent / 2;
    let trimmed = line.trim_start();

    let title = if let Some(value) = trimmed.strip_prefix("- ") {
        value.trim().to_owned()
    } else if let Some(stripped) = trimmed.strip_prefix('#') {
        stripped.trim_start_matches('#').trim().to_owned()
    } else {
        return Err(XMindError::InvalidMarkdown(format!(
            "不支持的 Markdown 行：{}",
            line
        )));
    };

    if title.is_empty() {
        return Err(XMindError::InvalidMarkdown(
            "Markdown 节点标题不能为空".to_owned(),
        ));
    }

    Ok((depth, title))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;
    use zip::{write::SimpleFileOptions, ZipWriter};

    fn next_id() -> impl FnMut(&str) -> String {
        let mut seed = 0;
        move |prefix| {
            seed += 1;
            format!("{}-{}", prefix, seed)
        }
    }

    #[test]
    fn markdown_round_trip_keeps_hierarchy() {
        let mut factory = next_id();
        let original = "- 根节点\n  - 子节点A\n  - 子节点B\n    - 子节点B1\n";
        let tree = import_markdown(&mut factory, original).expect("markdown should parse");
        let exported = export_tree_to_markdown(&tree);
        assert!(exported.contains("子节点B1"));
        assert!(exported.contains("- 根节点"));
    }

    #[test]
    fn parse_xmind_content_json() {
        let dir = tempdir().expect("tempdir");
        let file_path = dir.path().join("sample.xmind");
        let file = std::fs::File::create(&file_path).expect("create zip");
        let mut writer = ZipWriter::new(file);
        writer
            .start_file("content.json", SimpleFileOptions::default())
            .expect("start file");
        writer
            .write_all(
                r#"[{"rootTopic":{"title":"根主题","children":{"attached":[{"title":"子主题"}]}}}]"#
                    .as_bytes(),
            )
            .expect("write content");
        writer.finish().expect("finish zip");

        let mut factory = next_id();
        let tree = parse_xmind_file(&mut factory, &file_path).expect("parse xmind");
        assert_eq!(tree[0].name, "根主题");
        assert_eq!(tree[0].children[0].name, "子主题");
    }
}
