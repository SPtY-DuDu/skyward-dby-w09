# SPDX-License-Identifier: AGPL-3.0-or-later
"""Query-only Fastbootd checks with no tablet connected."""
import io
import sys
import unittest
from unittest.mock import patch

import check_fastbootd as fb


class FastbootdLayout(unittest.TestCase):
    def run_check(self, layout, fault=None):
        seen = []

        def query(tool, serial, key):
            seen.append(key)
            if key == "is-userspace":
                return "no" if fault == "bootloader" else "yes"
            if key == "partition-size:super":
                if fault == "changed" and seen.count(key) > 1:
                    return "12288"
                return "10240"
            if key.startswith("is-logical:"):
                return "no" if fault == "missing" and key.endswith(":cust") else "yes"
            return "0" if fault == "invalid" else "1024"

        with patch.object(fb, "query", query), patch.object(sys, "stdout", io.StringIO()), \
                patch.object(sys, "argv", ["check", "mock", "--layout", layout]):
            fb.main()
        return seen

    def test_aosp(self):
        self.assertNotIn("is-logical:cust", self.run_check("aosp"))

    def test_harmony(self):
        self.assertIn("partition-size:cust", self.run_check("harmony"))

    def test_missing_cust(self):
        with self.assertRaisesRegex(SystemExit, "cust"):
            self.run_check("harmony", "missing")

    def test_invalid_size(self):
        with self.assertRaisesRegex(SystemExit, "Invalid size"):
            self.run_check("aosp", "invalid")

    def test_changed_super(self):
        with self.assertRaisesRegex(SystemExit, "Inconsistent"):
            self.run_check("aosp", "changed")

    def test_bootloader(self):
        with self.assertRaisesRegex(SystemExit, "userspace"):
            self.run_check("aosp", "bootloader")


if __name__ == "__main__":
    unittest.main()
