"""Arrange extracted 9288T V1.5 InstallShield groups for BBKEmu."""
import argparse
import hashlib
import subprocess
from pathlib import Path
import shutil
import tempfile


def extract_installer(installer, work):
    # Only unpack the known V1.5 data cabinets. Never launch the installer.
    blob = installer.read_bytes()
    if hashlib.sha256(blob).hexdigest() != (
        "54aac1a8f269b1a9aaa386116b943ec7bdc6cf7beaff4e7649483d10fa596251"
    ):
        raise ValueError("Expected the 9288T V1.5 installer from 9288TV1.5azcx.rar")
    for name in ("data1.hdr", "data1.cab", "data2.cab"):
        marker = f"{name}\0Disk1\\{name}\0".encode("ascii")
        start = blob.index(marker) + len(marker)
        _, size, data = blob[start:].split(b"\0", 2)
        (work / name).write_bytes(data[:int(size)])
    subprocess.run(
        ["unshield", "-e", "GBK", "-d", "groups", "x", "data1.cab"],
        cwd=work,
        check=True,
    )
    return work / "groups"


def destination(group):
    if group.endswith("程序"):
        return Path("程序")
    if group in ("数据", "kenel"):
        return Path("数据")
    if group in ("音素发音", "例词发音"):
        return Path("国际音标", group)
    if group == "英语900数据":
        return Path("英语900句")
    if group.endswith("数据"):
        name = group[:-2]
        if name in ("宠物单词", "翻译", "情景会话", "英语世界", "迷你故事", "脑筋急转弯", "相册"):
            return Path(name)
        return Path("学习数据")
    return None


def prepare(groups, model_dir):
    target = model_dir / "系统恢复目录"
    if target.exists():
        raise FileExistsError(f"Refusing to replace {target}")
    with tempfile.TemporaryDirectory(dir=model_dir) as work:
        if groups.is_file():
            groups = extract_installer(groups, Path(work))
        tree = Path(work) / "系统恢复目录"
        system = tree / "系统"
        for group in groups.iterdir():
            folder = destination(group.name)
            if folder is None or not group.is_dir() or group.is_symlink():
                continue
            out = system / folder
            out.mkdir(parents=True, exist_ok=True)
            for source in group.iterdir():
                if not source.is_file() or source.is_symlink():
                    continue
                if folder.name == "程序":
                    with source.open("rb") as f:
                        if f.read(4) != b"KF2\0":
                            raise ValueError(f"Unexpected device program: {source}")
                with source.open("rb") as src, (out / source.name).open("xb") as dst:
                    shutil.copyfileobj(src, dst)
        for name in ("程序/时间.exe", "程序/情景会话.exe", "程序/初中语法.exe",
                     "数据/StartConfig.inf", "学习数据/初中英语语法解题.abc"):
            if not (system / name).is_file():
                raise ValueError(f"Missing {name}. Check the V1.5 groups and GBK filenames.")
        tree.rename(target)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("groups", type=Path, help="V1.5 setup EXE or directory of extracted groups")
    parser.add_argument("model_dir", type=Path, help="Existing bbkemu/9288T directory")
    args = parser.parse_args()
    prepare(args.groups, args.model_dir)
