# 项目快照: \\?\B:\Sal_program\Underwater\Rust\treesnap

**生成时间**: 2025-10-17 16:00:54
**文件数**: 9
**总大小**: 9.7 KB

---

## 📁 目录结构

```
📁 /
  ├── 📄 Cargo.toml
  ├── 📁 src
    ├── 📄 filter.rs
    ├── 📄 formatter.rs
    ├── 📄 lib.rs
    ├── 📄 main.rs
    ├── 📄 types.rs
    ├── 📄 walker.rs
```

---

## 📄 文件列表

1. `Cargo.toml` (175 B)
2. `src\filter.rs` (1.7 KB)
3. `src\formatter.rs` (2.9 KB)
4. `src\lib.rs` (1.2 KB)
5. `src\main.rs` (1.4 KB)
6. `src\types.rs` (697 B)
7. `src\walker.rs` (1.7 KB)

---

## 📝 文件内容

### `Cargo.toml`

```toml
[package]
name = "treesnap"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4.5", features = ["derive"] }
walkdir = "2.5"
anyhow = "1.0"
chrono = "0.4"

```

### `src\filter.rs`

```rs
//# 过滤规则
use std::path::Path;

pub struct FileFilter {
    ignore_files: Vec<String>,
    ignore_extensions: Vec<String>,
    include_extensions: Vec<String>,
}

impl FileFilter {
    pub fn new(
        ignore_files: Vec<String>,
        ignore_extensions: Vec<String>,
        include_extensions: Vec<String>,
    ) -> Self {
        Self {
            ignore_files,
            ignore_extensions,
            include_extensions,
        }
    }

    /// 判断是否应该包含文件**内容**
    pub fn should_include_content(&self, path: &Path) -> bool {
        let file_name = path.file_name().unwrap().to_string_lossy();
        
        // 1. 检查忽略的文件名
        if self.ignore_files.iter().any(|ignore| {
            // 支持通配符 *.json
            if ignore.starts_with('*') {
                file_name.ends_with(&ignore[1..])
            } else {
                file_name.as_ref() == ignore
            }
        }) {
            return false;
        }

        // 2. 检查扩展名
        if let Some(ext) = path.extension() {
            let ext_str = ext.to_string_lossy().to_string();
            
            // 忽略指定后缀
            if self.ignore_extensions.contains(&ext_str) {
                return false;
            }
            
            // 只包含指定后缀
            if !self.include_extensions.is_empty() {
                return self.include_extensions.contains(&ext_str);
            }
        }

        true
    }

    /// 判断是否应该遍历目录
    pub fn should_traverse(&self, _path: &Path) -> bool {
        // 暂时不过滤目录，始终遍历
        true
    }
}

```

### `src\formatter.rs`

```rs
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

```

### `src\lib.rs`

```rs
// src/lib.rs
pub mod filter;
pub mod formatter;
pub mod types;
pub mod walker;

use anyhow::Result;
use types::{SnapConfig, Snapshot};

/// 生成快照的主函数（供测试和库调用）
pub fn generate_snapshot(config: &SnapConfig) -> Result<Snapshot> {
    let filter = filter::FileFilter::new(
        config.ignore_files.clone(),
        config.ignore_extensions.clone(),
        config.include_extensions.clone(),
    );

    let files = walker::walk_directory(config, &filter)?;
    let total_size: u64 = files.iter()
        .filter(|f| !f.is_dir)
        .map(|f| f.size)
        .sum();

    Ok(Snapshot {
        root: config.target_path.clone(),
        files,
        total_size,
        timestamp: chrono::Local::now()
            .format("%Y-%m-%d %H:%M:%S")
            .to_string(),
    })
}

/// 生成并保存快照
pub fn snapshot_to_file(config: &SnapConfig) -> Result<()> {
    let snapshot = generate_snapshot(config)?;
    
    let filter = filter::FileFilter::new(
        config.ignore_files.clone(),
        config.ignore_extensions.clone(),
        config.include_extensions.clone(),
    );
    
    formatter::format_snapshot(&snapshot, &config.output_path, &filter)?;
    Ok(())
}

```

### `src\main.rs`

```rs
use clap::Parser;
use anyhow::Result;
use treesnap::{types::SnapConfig, snapshot_to_file};

#[derive(Parser)]
#[command(name = "treesnap")]
#[command(about = "生成项目结构快照到 Markdown", long_about = None)]
struct Args {
    /// 要扫描的目录路径
    #[arg(default_value = ".")]
    target: std::path::PathBuf,

    /// 输出文件路径
    #[arg(short, long, default_value = "snapshot.md")]
    output: std::path::PathBuf,

    /// 最大扫描深度
    #[arg(short, long, default_value_t = 5)]
    depth: usize,

    /// 要忽略的文件名（逗号分隔，支持通配符 *.lock）
    #[arg(long, value_delimiter = ',')]
    ignore: Vec<String>,

    /// 要忽略的文件扩展名（逗号分隔）
    #[arg(long, value_delimiter = ',')]
    ignore_ext: Vec<String>,

    /// 只包含这些扩展名的文件（逗号分隔）
    #[arg(long, value_delimiter = ',')]
    include_ext: Vec<String>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let config = SnapConfig {
        target_path: args.target.canonicalize()?,
        output_path: args.output,
        max_depth: args.depth,
        ignore_files: args.ignore,
        ignore_extensions: args.ignore_ext,
        include_extensions: args.include_ext,
    };

    println!("🔍 扫描目录: {}", config.target_path.display());
    
    snapshot_to_file(&config)?;
    
    println!("✅ 快照已保存到: {}", config.output_path.display());
    Ok(())
}

```

### `src\types.rs`

```rs
//# 数据结构定义
use std::path::PathBuf;

/// 文件节点
#[derive(Debug, Clone)]
pub struct FileNode {
    pub path: PathBuf,
    pub relative_path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub depth: usize,
}

/// 快照配置
#[derive(Debug, Clone)]
pub struct SnapConfig {
    pub target_path: PathBuf,
    pub output_path: PathBuf,
    pub max_depth: usize,
    pub ignore_files: Vec<String>,
    pub ignore_extensions: Vec<String>,
    pub include_extensions: Vec<String>,
}

/// 快照结果
#[derive(Debug)]
pub struct Snapshot {
    pub root: PathBuf,
    pub files: Vec<FileNode>,
    pub total_size: u64,
    pub timestamp: String,
}

```

### `src\walker.rs`

```rs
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

```

