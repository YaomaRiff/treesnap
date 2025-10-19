//# Markdown 格式化
use crate::types::{FileNode, Snapshot};
use anyhow::Result;
use std::fs;

pub fn format_snapshot(snapshot: &Snapshot, output_path: &std::path::Path, filter: &crate::filter::FileFilter) -> Result<()> {
    let mut output = String::new();

    // 1. 头部信息
    output.push_str(&format!("# 项目快照: {}\n\n", snapshot.root.display()));
    output.push_str(&format!("**生成时间**: {}\n", snapshot.timestamp));
    output.push_str(&format!("**文件数**: {}\n", snapshot.files.len()));
    output.push_str(&format!("**总大小**: {}\n\n", format_size(snapshot.total_size)));
    output.push_str("---\n\n");

    // 2. 目录树
    output.push_str("## 📁 目录结构\n\n```\n");
    output.push_str(&format_tree(&snapshot.files));
    output.push_str("```\n\n---\n\n");

    // 3. 文件列表
    output.push_str("## 📄 文件列表\n\n");
    let files: Vec<_> = snapshot.files.iter().filter(|f| !f.is_dir).collect();
    for (i, node) in files.iter().enumerate() {
        output.push_str(&format!(
            "{}. `{}` ({})\n",
            i + 1,
            node.relative_path.display(),
            format_size(node.size)
        ));
    }
    output.push_str("\n---\n\n");

    // 4. 文件内容
    output.push_str("## 📝 文件内容\n\n");
    for node in files {
        if !filter.should_include_content(&node.path) {
            continue;
        }

        output.push_str(&format!("### `{}`\n\n", node.relative_path.display()));
        
        if let Ok(content) = fs::read_to_string(&node.path) {
            let ext = node.path.extension()
                .and_then(|e| e.to_str())
                .unwrap_or("");
            output.push_str(&format!("```{}\n{}\n```\n\n", ext, content));
        } else {
            output.push_str("*（二进制文件）*\n\n");
        }
    }

    // 写入文件
    fs::write(output_path, output)?;
    Ok(())
}

fn format_tree(nodes: &[FileNode]) -> String {
    let mut output = String::new();
    
    for node in nodes {
        let indent = "  ".repeat(node.depth);
        let icon = if node.is_dir { "📁" } else { "📄" };
        let name = node.relative_path.file_name()
            .unwrap_or(node.relative_path.as_os_str())
            .to_string_lossy();
        
        if node.depth == 0 {
            output.push_str(&format!("{} {}/\n", icon, name));
        } else {
            let connector = "├── ";
            output.push_str(&format!("{}{}{} {}\n", indent, connector, icon, name));
        }
    }
    
    output
}

fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    
    if bytes < KB {
        format!("{} B", bytes)
    } else if bytes < MB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    }
}
