import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("test.py").resolve()
FRAME = "beefed010202000501a501000001416b72"
SPECIAL = "beefed010203000001a10000"


class ToolTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)

    def invoke(self, *args, **env):
        return subprocess.run([sys.executable, SCRIPT, *args], cwd=self.root,
                              env={**os.environ, **env}, capture_output=True, text=True)

    def check(self, code, *args, **env):
        p = self.invoke("run", *args, "--json", **env)
        self.assertEqual(p.returncode, code, p.stderr or p.stdout)
        result = json.loads(p.stdout)
        self.assertEqual(result["status"], ("PASS", "FAIL", "UNVERIFIED")[code])
        self.assertEqual(result["rerun"][1:], ["tools/test.py", "run", *args, "--json"])
        if result["evidence"]:
            saved = self.root / result["evidence"] / "result.json"
            self.assertEqual(json.loads(saved.read_text(encoding="utf8")), result)
        return result

    def test_list_and_arguments(self):
        self.assertIn("usage:", self.invoke().stdout)
        jobs = json.loads(self.invoke("list", "--json").stdout)
        self.assertEqual(set(jobs), {"quick", "file", "vfs", "trace"})
        self.assertEqual(jobs["quick"]["steps"], ["cargo build", "cargo test"])
        self.check(2, "unknown")
        self.check(2, "trace")
        self.check(2, "file", "--input", "x")

    def test_trace(self):
        path = self.root / "sample trace"
        args = ("trace", "--input", path.name)
        self.check(2, *args)
        for data, code, message in [
            ("", 2, "0 frames"),
            (SPECIAL, 2, "1 pre-CMP"),
            (SPECIAL + FRAME, 0, "1 frames"),
            (FRAME + SPECIAL, 1, "byte 17"),
            (FRAME[:-2], 1, "truncated"),
            (FRAME[:-2] + "00", 1, "CRC"),
            ("00" + FRAME[2:], 1, "header"),
            ("xyz", 1, "line 1"),
            (FRAME[:12] + "\nPalm to host: " + FRAME + "\nhost to Palm: " + FRAME[12:], 0, "2 frames"),
        ]:
            with self.subTest(data=data):
                path.write_text("host to Palm: " + data, encoding="utf8")
                result = self.check(code, *args)
                self.assertIn(message, result["reason"])
                human = self.invoke("run", *args)
                self.assertEqual(human.returncode, code)
                self.assertEqual(human.stdout.split()[0], result["status"])

    def test_no_cargo(self):
        result = self.check(2, "quick", PATH="")
        self.assertEqual(result["pending"], ["cargo test"])

    def test_failed_build_stops(self):
        (self.root / "Cargo.toml").write_text("[broken", encoding="utf8")
        result = self.check(1, "quick")
        self.assertEqual(result["step"], "cargo build")
        self.assertEqual(result["pending"], ["cargo test"])
        folder = self.root / result["evidence"]
        self.assertIn(b"error", (folder / "cargo-build.log").read_bytes())
        self.assertFalse((folder / "cargo-test.log").exists())

    def test_occupied_port(self):
        with socket.create_server(("127.0.0.1", 14238)):
            result = self.check(2, "vfs")
            self.assertIn("14238", result["reason"])

    @unittest.skipUnless(sys.platform == "linux", "Linux TIME_WAIT")
    def test_closed_connection_does_not_block_vfs(self):
        with socket.create_server(("127.0.0.1", 14238)) as server:
            with socket.create_connection(server.getsockname()) as client:
                server.accept()[0].close()
                self.assertEqual(client.recv(1), b"")
        result = self.check(2, "vfs", PATH="")
        self.assertIn("cargo", result["reason"])


if __name__ == "__main__":
    unittest.main()
