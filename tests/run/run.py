"""Run the suite controller against disposable workers, without starting Tart or Xcode."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


class SuiteTests(unittest.TestCase):
    def test_vm_startup_failure_only_costs_one_attempt(self):
        result = self.run_suite("4", failures="3:startup")
        self.assertIn("4 passed in 5 attempts", result)
        self.assertTrue((self.batch / "run-3/vm.log").exists())
        self.assertTrue((self.batch / "pass-5").exists())
        self.assertEqual(self.installs(), 1)

    def test_assertion_stops_until_review_and_keeps_the_first_two_passes(self):
        result = self.run_suite("4", failures="3:assertion", success=False)
        self.assertIn("2/4 passes saved. 2 more needed.", result)
        self.assertIn("Investigate the failure", result)
        self.assertIn("If the failure looks like a flake", result)
        self.assertIn(f"tests/run.sh resume {self.batch}", result)
        self.assert_failed_gallery(3)
        self.assertFalse((self.batch / "run-4").exists())

        result = self.run_suite("resume", self.batch)
        self.assertIn("Resuming with 2/4 passes after 3 attempts", result)
        self.assertIn("4 passed in 5 attempts", result)
        self.assertEqual(self.installs(), 1)
        self.assertTrue((self.batch / "run-3/gallery/index.html").exists())
        self.run_suite("resume", self.batch, success=False)

    def test_each_failure_stops_for_review_without_discarding_progress(self):
        self.run_suite("4", failures="2:assertion", success=False)
        result = self.run_suite("resume", self.batch, failures="4:difference", success=False)
        self.assertIn("2/4 passes saved. 2 more needed.", result)
        self.assertIn("tests/run.sh resume", result)
        self.assert_review_gallery("difference")
        self.assertFalse((self.batch / "run-5").exists())

        result = self.run_suite("resume", self.batch, failures="5:startup")
        self.assertIn("4 passed in 7 attempts", result)
        self.assertEqual(self.installs(), 1)

    def test_success_resets_consecutive_vm_retries(self):
        result = self.run_suite("4", failures="2:startup 3:mount 5:mount 6:startup")
        self.assertEqual(result.count("Retrying automatically (2/2)"), 2)
        self.assertIn("4 passed in 8 attempts", result)
        self.assertEqual(self.installs(), 1)

    def test_third_vm_startup_error_stops_until_investigation(self):
        result = self.run_suite("4", failures="2:startup 3:mount 4:startup", success=False)
        self.assertIn("VM startup failed 3 times in a row", result)
        self.assertIn("1/4 passes saved. 3 more needed.", result)
        self.assertIn("tests/run.sh resume", result)
        self.assertFalse((self.batch / "run-5").exists())
        self.assertEqual(self.installs(), 0)

        result = self.run_suite("resume", self.batch)
        self.assertIn("4 passed in 7 attempts", result)

    def test_local_failure_blocks_an_automatic_retry(self):
        self.run_suite("4", failures="1:startup local:fail", success=False)
        self.assertFalse((self.batch / "run-2").exists())

    def test_source_or_reference_change_invalidates_progress(self):
        self.run_suite("4", failures="2:assertion", success=False)
        for name in ["src/app.swift", "tests/ui/reference.png"]:
            path = self.root / name
            path.parent.mkdir(exist_ok=True)
            path.write_text("changed")
            result = self.run_suite("resume", self.batch, success=False)
            self.assertIn("Test inputs changed", result)
            self.assertFalse((self.batch / "run-3").exists())
            path.unlink()

    def test_input_change_during_a_round_stops_before_publication(self):
        result = self.run_suite("4", failures="2:edit", success=False)
        self.assertIn("Test inputs changed", result)
        self.assertEqual(self.index.read_text(), "previous gallery")
        self.assertFalse((self.batch / "pass-2").exists())
        self.assertFalse((self.batch / "run-3").exists())

    def test_new_and_changed_screens_show_in_the_main_gallery(self):
        for failure in ["new", "difference"]:
            for mode in [[], ["gallery"], ["4"]]:
                with self.subTest(failure=failure, mode=mode):
                    self.index.write_text("previous gallery")
                    result = self.run_suite(*mode, failures=f"1:{failure}", success=False)
                    self.assertIn("New or changed captures to review: 1", result)
                    self.assert_review_gallery(failure)

    def test_new_screens_stay_out_when_another_test_fails(self):
        self.run_suite(failures="1:new local:fail", success=False)
        self.assert_failed_gallery(1)

    def test_incomplete_screens_go_to_the_failed_run(self):
        for failure in ["missing", "partial", "missing_file"]:
            with self.subTest(failure=failure):
                result = self.run_suite("4", failures=f"1:{failure}", success=False)
                self.assertIn("0/4 passes saved. 4 more needed.", result)
                self.assertIn("Investigate the failure", result)
                self.assertIn("tests/run.sh resume", result)
                self.assert_failed_gallery(1)
                capture = self.iphone_capture(self.batch / "run-1/gallery")
                self.assertEqual(capture["status"], "missing_capture")
                self.assertFalse((self.batch / "run-2").exists())

    def test_everyday_checks_run_once(self):
        self.run_suite(failures="1:startup", success=False)
        self.assertFalse((self.batch / "run-2").exists())
        self.run_suite("mac", "welcome")
        self.assertTrue((self.batch / "run-1/mac/report.json").exists())
        self.assertEqual(self.index.read_text(), "previous gallery")
        self.run_suite("gallery")
        self.assertEqual(self.index.read_text().strip(), "new gallery")
        self.assertEqual(self.installs(), 0)
        self.run_suite()
        self.assertEqual(self.installs(), 1)
        self.assertFalse((self.batch / "run-2").exists())

    def test_verify_earlier_passes_after_resume(self):
        self.run_suite("4", failures="4:assertion", success=False)
        (self.batch / "run-2/mac.sha256").write_text("wrong")
        result = self.run_suite("resume", self.batch, success=False)
        self.assertIn("executable in run 2 differs", result)

    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        subprocess.run(["git", "init", "--quiet"], cwd=self.root, check=True)
        fixture = Path(__file__).resolve().parent
        repo = fixture.parents[1]
        for name in ["tests/run.sh", "tests/ui/screen_gallery/gallery.py", "packaging/apple/build_inputs.py"]:
            destination = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(repo / name, destination)

        viewer = self.root / "tests/ui/screen_gallery/viewer"
        viewer.mkdir()
        shutil.copy(fixture / "build.sh", viewer)
        for name in ["cargo", "tests/ui/vm/host.sh", "packaging/apple/install_review_apps.py"]:
            worker = self.root / name
            worker.parent.mkdir(parents=True, exist_ok=True)
            with os.fdopen(os.open(worker, os.O_WRONLY | os.O_CREAT, 0o755), "wb") as output:
                output.write((fixture / "worker.py").read_bytes())

        self.index = self.root / ".scratch/gallery/index.html"
        self.index.parent.mkdir(parents=True)
        self.index.write_text("previous gallery")

    def run_suite(self, *args, failures="", success=True):
        env = dict(os.environ, PATH=f"{self.root}:{os.environ['PATH']}", FAILURES=failures)
        result = subprocess.run(
            ["/bin/bash", "tests/run.sh", "--monitored", *args],
            cwd=self.root,
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            timeout=30,
        )
        self.assertEqual(result.returncode, 0 if success else 1, result.stdout)
        for line in result.stdout.splitlines():
            if line.startswith("Suite logs: "):
                self.batch = Path(line.removeprefix("Suite logs: "))
        return result.stdout

    def assert_failed_gallery(self, attempt):
        self.assertEqual(self.index.read_text(), "previous gallery")
        self.assertTrue((self.batch / f"run-{attempt}/gallery/index.html").exists())
        self.assertEqual(self.installs(), 0)

    def assert_review_gallery(self, failure):
        self.assertEqual(self.index.read_text().strip(), "new gallery")
        capture = self.iphone_capture(self.index.parent)
        self.assertEqual(capture["status"], "difference")
        self.assertEqual(capture["reference"] is None, failure == "new")
        self.assertEqual(self.installs(), 0)

    def iphone_capture(self, gallery):
        report = (gallery / "report.js").read_text()
        data = json.loads(report.removeprefix("window.gallery_report = ").removesuffix(";"))
        return data["captures"]["iphone/agent/welcome/initial"]

    def installs(self):
        record = self.root / "installs"
        return len(record.read_text().splitlines()) if record.exists() else 0


if __name__ == "__main__":
    unittest.main()
