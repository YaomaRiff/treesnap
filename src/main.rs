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
