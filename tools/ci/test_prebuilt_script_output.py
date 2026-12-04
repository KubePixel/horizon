"""`script_output` finds a build script's `cargo:` lines in Cargo's old (`<hash>/output`) and new (`<hash>/run/stdout`)
build-folder layouts."""
import importlib.util
from pathlib import Path
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("prebuilt_game", ROOT / "tools/prebuilt_game.py")
PREBUILT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PREBUILT)


class ScriptOutput(unittest.TestCase):
    def test_both_layouts(self):
        with tempfile.TemporaryDirectory() as tmp:
            old, new = Path(tmp, "old"), Path(tmp, "new")
            (old / "out").mkdir(parents=True)
            (old / "output").write_text("cargo:a\n")
            (new / "out").mkdir(parents=True)
            (new / "run").mkdir()
            (new / "run" / "stdout").write_text("cargo:a\n")
            (new / "run" / "root-output").write_text(str(new / "out"))
            self.assertEqual(PREBUILT.script_output(old / "out"), old / "output")
            self.assertEqual(PREBUILT.script_output(new / "out"), new / "run" / "stdout")


if __name__ == "__main__":
    unittest.main()
