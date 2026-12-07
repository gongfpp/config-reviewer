use serde::{Deserialize, Serialize};

/// 一条文件名规则：匹配条件 + 归属评审模块；template_id 仅为兼容字段。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub pattern: String,
    #[serde(default = "default_match_type")]
    pub match_type: String,
    pub system: String,
    pub template_id: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_match_type() -> String {
    "glob".into()
}

fn default_true() -> bool {
    true
}

/// 评审模块；default_template_id 是该模块唯一的评审规范来源。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemType {
    pub id: String,
    pub name: String,
    pub color: String,
    pub default_template_id: String,
}

/// 评审模板。`builtin` 的内置模板可被「另存覆盖」。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    pub id: String,
    pub name: String,
    pub content: String,
    #[serde(default)]
    pub input_instructions: String,
    #[serde(default)]
    pub output_instructions: String,
    #[serde(default = "default_output_format")]
    pub output_format: String,
    pub builtin: bool,
    #[serde(default)]
    pub overridden: bool,
    /// 本机使用的 JSON Schema；空字符串表示不做结构校验。
    #[serde(default)]
    pub validation_schema: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleSet {
    pub id: String,
    pub name: String,
    pub builtin: bool,
    pub rules: Vec<Rule>,
}

/// 扫描得到的单个文件条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanEntry {
    /// 相对来源的路径。
    pub path: String,
    /// 工作区中的绝对路径。
    pub abs_path: String,
    pub name: String,
    pub ext: String,
    /// json / excel / word / text / binary / other
    pub kind: String,
    pub size: u64,
    pub system: Option<String>,
    pub rule_id: Option<String>,
    pub template_id: Option<String>,
    pub matched: bool,
    #[serde(default)]
    pub selected: bool,
    pub chunks: usize,
    pub parse_status: String,
    pub parse_error: Option<String>,
    pub preview: String,
    pub text_len: usize,
    /// 原文件 SHA-256，仅保存摘要，不保存源正文。
    #[serde(default)]
    pub source_hash: String,
    #[serde(default)]
    pub validation_issues: Vec<String>,
    /// added / modified / unchanged / 空字符串（没有可比较基线）。
    #[serde(default)]
    pub change_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub task_id: String,
    pub source_type: String,
    pub source_ref: String,
    /// 本次扫描的来源目录绝对路径列表（多目录扫描时为多个，单目录时为一个）。
    #[serde(default)]
    pub source_dirs: Vec<String>,
    pub total_files: u64,
    pub matched_files: u64,
    pub total_bytes: u64,
    pub entries: Vec<ScanEntry>,
    pub workspace: String,
    pub rule_set: RuleSet,
    pub templates: Vec<Template>,
    pub systems: Vec<SystemType>,
}

/// 结构化引用：文件 + 定位 + 片段。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Citation {
    pub file: String,
    pub locator: String,
    pub snippet: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileResult {
    pub file: String,
    pub system: Option<String>,
    pub template_id: String,
    pub verdict: String,
    #[serde(default)]
    pub basis: Vec<String>,
    #[serde(default)]
    pub risks: Vec<String>,
    #[serde(default)]
    pub remediations: Vec<String>,
    #[serde(default)]
    pub citations: Vec<Citation>,
    pub chunks: usize,
    pub duration_ms: u64,
    pub raw: String,
    pub error: Option<String>,
    #[serde(default)]
    pub source_hash: String,
    #[serde(default)]
    pub local_validation_issues: Vec<String>,
    #[serde(default)]
    pub change_status: String,
}

/// 网关配置（API Key 仅内存/DPAPI，不进入历史与导出）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayConfig {
    /// 仅运行时会话标识，不接受 IPC 输入，也不写入配置或历史。
    #[serde(skip)]
    pub session_id: String,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_true")]
    pub allow_http: bool,
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
    #[serde(default)]
    pub api_key_header: String,
    #[serde(default)]
    pub proxy_url: String,
    #[serde(default = "default_true")]
    pub stream_enabled: bool,
}

fn default_timeout() -> u64 {
    180
}

/// 分析请求。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewRequest {
    pub task_id: String,
    #[serde(default)]
    pub workspace: String,
    pub files: Vec<ReviewFileInput>,
    pub cfg: GatewayConfig,
    #[serde(default)]
    pub concurrency: usize,
    #[serde(default = "default_threshold")]
    pub chunk_threshold: usize,
    #[serde(default = "default_chunk")]
    pub chunk_size: usize,
    /// per_file / per_file_system / single
    #[serde(default = "default_granularity")]
    pub granularity: String,
    /// standard / checklist / brief / json
    #[serde(default = "default_output_format")]
    pub output_format: String,
    /// 失败自动重试次数（不含首次）。
    #[serde(default = "default_retry")]
    pub retry_count: usize,
    #[serde(default)]
    pub source_type: String,
    #[serde(default)]
    pub source_ref: String,
    /// Every matched path in the current scan, including parse failures.
    #[serde(default)]
    pub current_paths: Vec<String>,
    #[serde(default)]
    pub rule_set_id: String,
    #[serde(default)]
    pub incremental: bool,
    /// Calculated by the backend from the active review configuration.
    #[serde(default)]
    pub review_signature: String,
}

fn default_threshold() -> usize {
    12000
}
fn default_chunk() -> usize {
    8000
}
fn default_granularity() -> String {
    "per_file".to_string()
}
fn default_output_format() -> String {
    "standard".to_string()
}
fn default_retry() -> usize {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewFileInput {
    pub path: String,
    pub abs_path: String,
    pub name: String,
    pub kind: String,
    pub system: Option<String>,
    pub template_id: String,
    pub template_content: String,
    #[serde(default = "default_output_format")]
    pub output_format: String,
    #[serde(default)]
    pub source_hash: String,
    #[serde(default)]
    pub local_validation_issues: Vec<String>,
    #[serde(default)]
    pub change_status: String,
}

/// File-level delta against the latest complete review with matching criteria.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewDiff {
    pub baseline_task_id: String,
    pub baseline_created_at: i64,
    pub added: usize,
    pub modified: usize,
    pub unchanged: usize,
    pub deleted_paths: Vec<String>,
}

/// 分析进度事件负载。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewProgress {
    pub task_id: String,
    pub index: usize,
    pub total: usize,
    pub file: String,
    pub phase: String,
    pub delta: Option<String>,
    pub result: Option<FileResult>,
}
