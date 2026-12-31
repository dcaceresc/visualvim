"""Prueba de terminal y mediciones locales en Linux, sin dependencias de Python."""
import fcntl
import os
import pty
import select
import statistics
import struct
import subprocess
import tempfile
import termios
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def resize(fd, width, height):
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", height, width, 0, 0))


def read_until(fd, token):
    output = bytearray()
    end = time.monotonic() + 3
    while token not in output:
        if not select.select([fd], [], [], max(0, end - time.monotonic()))[0]:
            raise AssertionError((token, output[-200:]))
        output.extend(os.read(fd, 65536))


def test(folder, embedded):
    master, slave = pty.openpty()
    resize(master, 90, 25)
    path = folder / "ejemplo.txt"
    path.write_text("inicio\nsegunda\n")
    cmd = [ROOT / "target/release/visualvim"] if embedded else [
        "nvim", "-i", "NONE", "-u", ROOT / "assets/nvim/init.lua"
    ]
    env = dict(os.environ, TERM="xterm-256color", NVIM_APPNAME="visualvim-poc",
               XDG_STATE_HOME=str(folder), XDG_DATA_HOME=str(folder),
               XDG_CACHE_HOME=str(folder), XDG_CONFIG_HOME=str(folder))
    start = time.perf_counter()
    process = subprocess.Popen([*cmd, path], stdin=slave, stdout=slave,
                               stderr=slave, cwd=folder, env=env)
    os.close(slave)

    def send(data):
        os.write(master, data)

    try:
        read_until(master, b"VisualVim" if embedded else b"inicio")
        startup = 1000 * (time.perf_counter() - start)
        send(b"i")
        read_until(master, b"INSERT")
        samples = []
        for char in b"zx" * 30:
            token = bytes([char])
            start = time.perf_counter()
            send(token)
            read_until(master, token)
            samples.append(1000 * (time.perf_counter() - start))
        send(b"\x1b")
        time.sleep(.15)
        if embedded:
            send(b"v")
            # In NO_COLOR the final AL of NORMAL is unchanged and is not redrawn.
            read_until(master, b"VISU")
            resize(master, 96, 19)
            read_until(master, b"VisualVim")
            send(b"\x1b")
            time.sleep(.15)
            # Click on line two and insert a literal bracketed paste.
            send(b"\x1b[<0;8;4M\x1b[<0;8;4m")
            time.sleep(.1)
            send("I\x1b[200~ñ<abc>\x1b[201~".encode())
            time.sleep(.1)
            send(b"\x1b")
            time.sleep(.15)
        pids = [process.pid]
        if embedded:
            pids += Path(f"/proc/{process.pid}/task/{process.pid}/children").read_text().split()

        def ticks():
            return sum(sum(map(int, Path(f"/proc/{pid}/stat").read_text().split()[13:15]))
                       for pid in pids)

        rss = [int(Path(f"/proc/{pid}/status").read_text().split("VmRSS:")[1].split()[0])
               for pid in pids]
        initial = ticks()
        time.sleep(2)
        cpu = 100 * (ticks() - initial) / (2 * os.sysconf("SC_CLK_TCK"))
        send(b":wq\r")
        assert process.wait(timeout=3) == 0
        expected = "zx" * 30 + "inicio\n" + ("ñ<abc>" if embedded else "") + "segunda\n"
        assert path.read_text() == expected, path.read_text()
        print(f"{cmd[0]}  inicio {startup:.1f} ms  p50 {statistics.median(samples):.2f} ms"
              f"  p95 {sorted(samples)[56]:.2f} ms  RSS {rss} KiB  CPU reposo {cpu:.1f}%")
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        os.close(master)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        for embedded in (True, False):
            test(Path(tmp), embedded)
