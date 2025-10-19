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
