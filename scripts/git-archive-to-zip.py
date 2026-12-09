#!/usr/bin/env python3
"""把 git archive 的 tar 转成 zip，保留全部路径（含 .cargo/.github 等前导点文件）。

git archive --format=zip 在 Git for Windows 上会丢掉前导点文件，
导致内网构建缺少 .cargo/config.toml。改用 tar 中转可完整保留。
用法：python git-archive-to-zip.py <repo> <ref> <output.zip>
"""
import io
import pathlib
import subprocess
import sys
import tarfile
import zipfile

repo, ref, output = sys.argv[1], sys.argv[2], sys.argv[3]
output = pathlib.Path(output)
output.parent.mkdir(parents=True, exist_ok=True)

# 直接把 tar 写到临时文件：Windows 上通过 stdout 捕获二进制会被文本模式
# 改写行尾，导致 tarfile 读取失败。
tar_path = output.with_suffix(".raw.tar")
subprocess.run(
    ["git", "-C", repo, "archive", "--format=tar", "--output", str(tar_path), ref],
    check=True,
)

count = 0
with tarfile.open(tar_path) as tar, \
        zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    for member in tar:
        if not member.isfile():
            continue
        data = tar.extractfile(member).read()
        z.writestr(member.name.replace("\\", "/"), data)
        count += 1
tar_path.unlink(missing_ok=True)

# 自校验：必须是完整源码，含带点目录。
with zipfile.ZipFile(output) as z:
    assert z.testzip() is None, "zip CRC 校验失败"
    names = {n.replace("\\", "/").removeprefix("./").lower() for n in z.namelist()}
    required = ["src/app.tsx", "src-tauri/src/lib.rs", "package.json", ".cargo/config.toml"]
    missing = [r for r in required if r not in names]
    if missing:
        raise SystemExit(f"源码包缺少必要文件：{missing}")

print(f"source zip ok: {count} files")
