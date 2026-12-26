"""Installs, updates and removes Spotifast Tweaks with its real setup program.

Usage: python packaging/windows/test-tweaks-setup.py SETUP.exe VERSION
It uses the real identity and per-user folders, so it runs only in CI.
"""
import json
import os
from pathlib import Path
import subprocess
import sys
import time
import unittest

if os.environ.get("CI") != "true" or sys.platform != "win32":
    sys.exit("this test changes the user's own Spotifast; it runs only in CI on Windows")

import winreg

VERSION = sys.argv.pop()
SETUP = Path(sys.argv.pop()).resolve()
SILENT = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]
PROGRAMS = Path(os.environ["LOCALAPPDATA"], "Programs")
APP = PROGRAMS / "Spotifast Tweaks"
EXE = APP / "spotifast.exe"
DATA = APP / "spotifast-data"
ORIGINAL = Path(os.environ["APPDATA"], "paolino", "spotifast", "config", "settings.json")
RUN = r"Software\Microsoft\Windows\CurrentVersion\Run"
LINKS = r"Software\Classes\spotify\shell\open\command"
SHORTCUT = Path(os.environ["APPDATA"], r"Microsoft\Windows\Start Menu\Programs\Spotifast Tweaks.lnk")


def install():
    log = Path(os.environ["RUNNER_TEMP"], "setup.log")
    code = subprocess.run([SETUP, *SILENT, f"/LOG={log}"], timeout=180).returncode
    if code:
        raise AssertionError(f"setup exited with {code}\n{log.read_text(errors='replace')}")


def uninstall():
    subprocess.run([APP / "unins000.exe", *SILENT], check=True, timeout=120)
    # The uninstaller goes on in a copy of itself.
    wait(lambda: not (APP / "unins000.exe").exists(), "the uninstaller to finish")


def wait(ready, what):
    for _ in range(150):
        if ready():
            return
        time.sleep(0.2)
    raise AssertionError(f"timed out waiting for {what}")


def value(path, name):
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, path) as key:
            return winreg.QueryValueEx(key, name)[0]
    except FileNotFoundError:
        return None


def put(path, name, text):
    with winreg.CreateKey(winreg.HKEY_CURRENT_USER, path) as key:
        winreg.SetValueEx(key, name, 0, winreg.REG_SZ, text)


class SetupTest(unittest.TestCase):
    def test_it_lives_beside_the_original(self):
        # What an original Spotifast leaves: settings, links, its startup entry.
        ORIGINAL.parent.mkdir(parents=True, exist_ok=True)
        ORIGINAL.write_text(json.dumps({"sidebar_width": 333.0, "check_for_updates": False}))
        before = ORIGINAL.read_bytes()
        original = PROGRAMS / "Spotifast" / "spotifast.exe"
        original.parent.mkdir(parents=True, exist_ok=True)
        original.write_bytes(b"the original")
        put(LINKS, "", f'"{original}" "%1"')
        put(RUN, "Spotifast", f'"{original}"')

        install()
        for name in ("spotifast.exe", "README.md", "LICENSE", "spotifast-portable.txt"):
            self.assertTrue((APP / name).is_file(), name)
        self.assertTrue(SHORTCUT.is_file())
        printed = subprocess.run([EXE, "--version"], capture_output=True, text=True, timeout=30)
        self.assertEqual(printed.stdout.strip(), f"spotifast {VERSION}")

        # The first start copies the original's settings into its own folder.
        # A runner may have no OpenGL for the window, which comes later.
        running = subprocess.Popen([EXE])
        self.addCleanup(running.kill)
        settings = DATA / "config" / "settings.json"
        wait(settings.is_file, "the copied settings")
        self.assertEqual(json.loads(settings.read_text())["sidebar_width"], 333.0)

        # An update over a copy that runs closes it and keeps the settings.
        # Another process of this program stands in if the window failed.
        if running.poll() is None:
            install()
            self.assertIsNotNone(running.wait(timeout=20))
            print("updated over a running copy")
        else:
            install()
            print("the app had already ended; updated a copy that was not running")
        self.assertTrue(settings.is_file())

        put(RUN, "Spotifast Tweaks", f'"{EXE}" --start-hidden')
        uninstall()
        self.assertFalse(EXE.exists())
        self.assertFalse(SHORTCUT.exists())
        self.assertIsNone(value(RUN, "Spotifast Tweaks"))
        self.assertIsNone(value(r"Software\RegisteredApplications", "Spotifast Tweaks"))
        self.assertTrue(settings.is_file(), "a silent removal keeps the settings")

        # Nothing of the original's changed on the way.
        self.assertEqual(ORIGINAL.read_bytes(), before)
        self.assertEqual(original.read_bytes(), b"the original")
        self.assertEqual(value(LINKS, ""), f'"{original}" "%1"')
        self.assertEqual(value(RUN, "Spotifast"), f'"{original}"')


if __name__ == "__main__":
    unittest.main(verbosity=2)
