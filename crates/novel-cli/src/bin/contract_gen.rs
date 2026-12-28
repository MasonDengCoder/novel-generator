// dev-only 契约文档生成器（slice 04 full-contract-generation）。
//
// 用法：
//   contract-gen json [--out PATH]                 输出 JSON 契约清单（默认 stdout）
//   contract-gen markdown [--out PATH]             输出 Markdown 命令参考（默认 stdout）
//   contract-gen check --manifest PATH [--markdown PATH]  漂移检测（非零退出表示不一致）
//
// 本二进制是 `novel_cli::contracts::generate` 的 dev-only 消费者：只读命令契约注册表 +
// clap 语法树 + ErrorCatalog，不访问 storage / repository / services，不读 SQLite /
// `.novel/content`。生成产物为派生物，权威契约以 `contracts/cli/` 为准。

use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};
use novel_cli::contracts::generate::{build_manifest, render_markdown};

#[derive(Parser)]
#[command(
    name = "contract-gen",
    about = "novel CLI 契约文档生成器（slice 04 full-contract-generation）"
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// 输出 JSON 契约清单（机器消费）
    Json {
        #[arg(long, value_name = "PATH")]
        out: Option<PathBuf>,
    },
    /// 输出 Markdown 命令参考
    Markdown {
        #[arg(long, value_name = "PATH")]
        out: Option<PathBuf>,
    },
    /// 漂移检测：比较已提交生成产物与当前契约源
    Check {
        #[arg(long, value_name = "PATH")]
        manifest: PathBuf,
        #[arg(long, value_name = "PATH")]
        markdown: Option<PathBuf>,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Cmd::Json { out } => {
            let manifest = build_manifest();
            let text = serde_json::to_string_pretty(&manifest).unwrap() + "\n";
            write_out(&text, out.as_deref());
        }
        Cmd::Markdown { out } => {
            let manifest = build_manifest();
            let text = render_markdown(&manifest);
            write_out(&text, out.as_deref());
        }
        Cmd::Check { manifest, markdown } => run_check(&manifest, markdown.as_deref()),
    }
}

fn write_out(text: &str, out: Option<&Path>) {
    match out {
        Some(path) => {
            if let Err(e) = std::fs::write(path, text) {
                eprintln!("写入 {} 失败: {e}", path.display());
                std::process::exit(1);
            }
        }
        None => write_stdout(text),
    }
}

/// 写 stdout，忽略 broken pipe（管道下游如 `head` 提前关闭时不应 panic）。
fn write_stdout(text: &str) {
    use std::io::Write;
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    if let Err(e) = lock.write_all(text.as_bytes()) {
        if e.kind() != std::io::ErrorKind::BrokenPipe {
            eprintln!("写入 stdout 失败: {e}");
            std::process::exit(1);
        }
    }
}

fn run_check(manifest_path: &Path, markdown_path: Option<&Path>) {
    let manifest = build_manifest();
    let mut fail = false;

    let expected_json = serde_json::to_string_pretty(&manifest).unwrap() + "\n";
    match std::fs::read_to_string(manifest_path) {
        Ok(actual) if actual == expected_json => {}
        Ok(_) => {
            eprintln!(
                "漂移：{} 与当前契约源不一致。运行 `contract-gen json --out {}` 重新生成。",
                manifest_path.display(),
                manifest_path.display()
            );
            fail = true;
        }
        Err(e) => {
            eprintln!("无法读取 {}: {e}", manifest_path.display());
            fail = true;
        }
    }

    if let Some(md) = markdown_path {
        let expected_md = render_markdown(&manifest);
        match std::fs::read_to_string(md) {
            Ok(actual) if actual == expected_md => {}
            Ok(_) => {
                eprintln!(
                    "漂移：{} 与当前契约源不一致。运行 `contract-gen markdown --out {}` 重新生成。",
                    md.display(),
                    md.display()
                );
                fail = true;
            }
            Err(e) => {
                eprintln!("无法读取 {}: {e}", md.display());
                fail = true;
            }
        }
    }

    if fail {
        std::process::exit(1);
    }
    println!("契约产物一致。");
}
