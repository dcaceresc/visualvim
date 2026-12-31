"""Prueba de F2, selección y persistencia en Linux, sin restaurar proyectos."""
import json
import os
import pty
import shutil
import subprocess
import tempfile
import time
from contextlib import contextmanager
from pathlib import Path

from check import ROOT, read_until, resize

F2 = b"\x1bOQ"


@contextmanager
def editor(folder, target, sdk=True):
    master, slave = pty.openpty()
    resize(master, 100, 26)
    # Raw PTY assertions need complete styled labels. check_ui.mjs also tests NO_COLOR.
    env = dict(os.environ, NO_COLOR="", TERM="xterm-256color", XDG_STATE_HOME=str(folder / "state"),
               XDG_CACHE_HOME=str(folder / "cache"), XDG_DATA_HOME=str(folder / "data"),
               XDG_CONFIG_HOME=str(folder / "config"))
    if not sdk:
        env["PATH"] = str(folder / "bin")
    proc = subprocess.Popen([ROOT / "target/release/visualvim", target], env=env,
                            stdin=slave, stdout=slave, stderr=slave)
    os.close(slave)
    try:
        yield master
        os.write(master, b":qa!\r")
        assert proc.wait(timeout=7) == 0
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait()
        os.close(master)


def test(folder):
    (folder / "bin").mkdir()
    (folder / "bin/nvim").symlink_to(shutil.which("nvim"))
    root = folder / "Demo"
    api = root / "My Api"
    (api / "Properties").mkdir(parents=True)
    (api / "Backend.csproj").write_text(
        '<Project Sdk="Microsoft.NET.Sdk.Web"><PropertyGroup>'
        '<TargetFramework>net10.0</TargetFramework></PropertyGroup></Project>')
    (api / "Properties/launchSettings.json").write_text(json.dumps({"profiles": {
        "http": {"commandName": "Project"}, "https": {"commandName": "Project"},
        "IIS": {"commandName": "IISExpress"}}}))
    solution = root / "Demo.slnx"
    solution.write_text('<Solution><Project Path="My Api/Backend.csproj"/></Solution>')
    (root / "Other.slnx").write_text("<Solution/>")
    with editor(folder, root) as fd:
        read_until(fd, b"Other.slnx")
        os.write(fd, b"\r")
        read_until(fd, b"Backend")
        # Enter on http and on configuration, then close the selector.
        os.write(fd, b"jj\rj\r" + F2)
        time.sleep(.2)
    state, = (folder / "state/visualvim-poc/selections").glob("*.json")
    assert json.loads(state.read_text()) == {
        "project": str(api / "Backend.csproj"), "configuration": "Release", "profile": "http"}
    with editor(folder, solution, sdk=False) as fd:
        read_until(fd, b"Release")
        os.write(fd, b"\x1b[<0;3;1M\x1b[<0;3;1m")
        read_until(fd, b"lectura local")
        resize(fd, 38, 12)
        time.sleep(.4)
        os.write(fd, F2)
        time.sleep(.1)
    assert not (api / "obj").exists()
    print("Selector OK · varias soluciones, perfil, configuración, ratón y lectura sin SDK")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        test(Path(tmp))
