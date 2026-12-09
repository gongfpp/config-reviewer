#!/usr/bin/env python3
"""把已解压的源码目录打成 zip，供内网二次开发使用。

不依赖 git：CI 里的源码来自解密包，不是 git 仓库，`git archive` 无法工作。
用法：python package-source-zip.py <source_dir> <output.zip>
"""
import pathlib
import sys
import zipfile

src, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
out.parent.mkdir(parents=True, exist_ok=True)

# 只排除体积大、可由 npm/cargo 重新生成、或属于构建产物的目录。
EXCLUDE_DIRS = {
    ".git", "node_modules", "dist", "target", "artifacts",
    "__pycache__", ".offline", "tools", "ready-to-run",
}
EXCLUDE_SUFFIX = {".pyc", ".log"}
EXCLUDE_NAMES = {".DS_Store"}

count = 0
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    for path in sorted(src.rglob("*")):
        rel = path.relative_to(src)
        if any(part in EXCLUDE_DIRS for part in rel.parts):
            continue
        if not path.is_file() or path.suffix in EXCLUDE_SUFFIX or path.name in EXCLUDE_NAMES:
            continue
        arcsrc = rel.as_posix()
        # 按 UTF-8 写入，确保中文文件名在内网解压正常。
        info = zipfile.ZipInfo(arcsrc)
        info.compress_type = zipfile.ZIP_DEFLATED
        info.external_attr = 0o644 << 16
        z.writestr(info, path.read_bytes())
        count += 1

with zipfile.ZipFile(out) as z:
    assert z.testzip() is None, "zip CRC 校验失败"
    names = {n.lower() for n in z.namelist()}
    required = ["src/app.tsx", "src-tauri/src/lib.rs", "package.json", ".cargo/config.toml"]
    missing = [r for r in required if r not in names]
    if missing:
        raise SystemExit(f"源码包缺少必要文件：{missing}")
    if count < 20:
        raise SystemExit(f"源码包文件过少：{count}")

print(f"source zip ok: {count} files")
