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
