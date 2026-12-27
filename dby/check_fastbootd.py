# SPDX-License-Identifier: AGPL-3.0-or-later
"""Read-only DBY fastbootd smoke test. No reboot, unlock or flash operations."""
import argparse
import re
import subprocess
import sys

def query(tool, serial, name):
    result = subprocess.run([tool, "-s", serial, "getvar", name],
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            text=True, timeout=12, check=False)
    match = re.search(r"(?m)^" + re.escape(name) + r":\s*(\S+)", result.stdout)
    if result.returncode or not match:
        raise ValueError(result.stdout.strip() or "no response")
    return match[1]

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("serial")
    parser.add_argument("--fastboot", default="fastboot")
    parser.add_argument("--layout", choices=("aosp", "harmony"), default="harmony")
    args = parser.parse_args()
    def get(key):
        return query(args.fastboot, args.serial, key)
    if get("is-userspace") != "yes":
        sys.exit("Expected userspace fastbootd")
    initial = int(get("partition-size:super"), 0)
    if initial <= 0:
        sys.exit("Invalid super size")
    print("super", initial)
    total = 0
    names = ["system", "vendor", "odm", "hw_product"]
    if args.layout == "harmony":
        names.append("cust")
    for name in names:
        if get("is-logical:" + name) != "yes":
            sys.exit(name + " is not logical")
        size = int(get("partition-size:" + name), 0)
        if size <= 0 or size % 512:
            sys.exit("Invalid size for " + name)
        print(name, size)
        total += size
    if total > initial or int(get("partition-size:super"), 0) != initial:
        sys.exit("Inconsistent super size")
    print("Logical partition queries passed; physical recovery and writes not tested.")

if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
        sys.exit(str(exc))
