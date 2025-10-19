// 文件遍历逻辑
use crate::filter::FileFilter;
use crate::types::{FileNode, SnapConfig};
use anyhow::Result;
use std::fs;
use walkdir::WalkDir;

pub fn walk_directory(config: &SnapConfig, _filter: &FileFilter) -> Result<Vec<FileNode>> {
    let mut nodes = Vec::new();
    let base_path = &config.target_path;

    // 默认忽略的目录
    let default_ignores = vec![
    "target",
    ".git", 
    "node_modules",
    ".svn",
    ".hg",
    "Cargo.lock",
    "snapshot.md"
    ];

    for entry in WalkDir::new(base_path)
        .max_depth(config.max_depth)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            
            // 1. 过滤隐藏文件（.开头），但保留根目录 "."
            if name.starts_with('.') && name != "." {
                return false;
            }
            
            // 2. 过滤默认忽略的目录
            if default_ignores.iter().any(|&ignore| name == ignore) {
                return false;
            }
            
            true
        })
    {
        let entry = entry?;
        let path = entry.path();
        let relative = path.strip_prefix(base_path).unwrap_or(path);
        
        let depth = relative.components().count();
        
        let metadata = fs::metadata(path)?;
        let is_dir = metadata.is_dir();
        let size = if is_dir { 0 } else { metadata.len() };

        nodes.push(FileNode {
            path: path.to_path_buf(),
            relative_path: relative.to_path_buf(),
            is_dir,
            size,
            depth,
        });
    }

    Ok(nodes)
}
