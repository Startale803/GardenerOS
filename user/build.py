import os
import sys

base_address = 0x80400000
step = 0x20000
linker = "src/linker.ld"

apps = sorted(f for f in os.listdir("src/bin") if f.endswith(".rs"))
for app_id, app_file in enumerate(apps):
    app = app_file[: app_file.find(".")]
    lines = []
    lines_before = []
    with open(linker, "r", encoding="utf-8") as f:
        for line in f.readlines():
            lines_before.append(line)
            line = line.replace(hex(base_address), hex(base_address + step * app_id))
            lines.append(line)
    try:
        with open(linker, "w", encoding="utf-8") as f:
            f.writelines(lines)
        ret = os.system(f"cargo build --bin {app} --release")
        if ret != 0:
            sys.exit(ret)
        print(
            f"[build.py] application {app} start with address {hex(base_address + step * app_id)}"
        )
    finally:
        with open(linker, "w", encoding="utf-8") as f:
            f.writelines(lines_before)
