"""Shared Linux PTY, isolated VisualVim session and assertions."""
import fcntl
import os
import pty
import re
import select
import struct
import subprocess
import termios
import time
from contextlib import contextmanager
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def resize(fd, width, height):
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", height, width, 0, 0))


def read_until(fd, token):
    output = bytearray()
    end = time.monotonic() + 3
    while token not in output:
        if not select.select([fd], [], [], max(0, end - time.monotonic()))[0]:
            raise AssertionError((token, output[-200:]))
        output.extend(os.read(fd, 65536))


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


class Terminal:
    def __init__(self, fd):
        self.fd = fd
        self.output = b""

    def send(self, keys):
        self.output = b""
        os.write(self.fd, keys)

    def wait(self, condition, timeout=25):
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            if select.select([self.fd], [], [], .08)[0]:
                self.output = (self.output + os.read(self.fd, 65536))[-64000:]
            if condition():
                return
        raise AssertionError(re.sub(rb"\x1b\[[?0-9;]*[a-zA-Z]", b"", self.output)[-1800:])

    def expect(self, token):
        self.wait(lambda: token in self.output, 10)
