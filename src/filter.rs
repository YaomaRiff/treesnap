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
