"""Two real DAP sessions through VisualVim in a Linux PTY, with a temporary .NET API."""
import http.client
import json
import re
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from check_runner import Terminal, exited, free_port, fixture, request, F6
from check_selector import editor

F5, F9, F10 = b"\x1b[15~", b"\x1b[20~", b"\x1b[21~"


def expect_value(ui, value):
    # Ratatui can redraw only a changed number. Ignore cursor and RGB parameters.
    ui.wait(lambda: value in re.sub(rb"\x1b\[[?0-9;]*[a-zA-Z]", b" ", ui.output), 10)


def query(port):
    client = http.client.HTTPConnection("127.0.0.1", port, timeout=18)
    try:
        client.request("GET", "/41")
        return client.getresponse().read()
    finally:
        client.close()


def test(folder, attach=False):
    port = free_port()
    root = fixture(folder, port)
    src = root / "Program.cs"
    settings = root / "Properties/launchSettings.json"
    profiles = json.loads(settings.read_text())
    profiles["profiles"]["test"].update(commandLineArgs='--message "hello world"', workingDirectory="work")
    settings.write_text(json.dumps(profiles))
    (root / "work").mkdir()
    src.write_text('''var app = WebApplication.CreateBuilder(args).Build();
app.MapGet("/{id:int}", (int id) => {
    var result = id + 1;
    return result;
});
app.MapGet("/", () => app.Configuration["message"] + "-" + Environment.GetEnvironmentVariable("SAMPLE"));
File.WriteAllText("pid.txt", Environment.ProcessId.ToString());
app.Run();
''')
    # Keep the gutter click on line 3 whether Roslyn reports symbols or not.
    state = folder / "state/visualvim-poc"
    state.mkdir(parents=True)
    (state / "settings.json").write_text(json.dumps({"navigation": False}))
    with editor(folder, src) as fd, ThreadPoolExecutor(1) as pool:
        ui = Terminal(fd)
        ui.expect(b"Debug")
        time.sleep(.5)
        ui.send(b"3G")
        time.sleep(.2)
        ui.send(F9)
        ui.expect("○".encode())
        if attach:
            test_attach(ui, root, port, pool)
            return
        for i in range(2):
            if i == 1:
                # Toggle F9 off, then place it again using the gutter and start debugging.
                ui.send(F9)
                time.sleep(.3)
                ui.send(b"\x1b[<0;26;6M\x1b[<0;26;6m")
                ui.expect("○".encode())
                ui.send(F5)
            else:
                ui.send(F5)
            ui.wait(lambda: request(port) == b"hello world-value", 15)
            pid = (root / "work/pid.txt").read_text()
            print("API en ejecución", flush=True)
            pending = pool.submit(query, port)
            ui.expect(b"Variables")
            expect_value(ui, b"41")
            assert not pending.done()
            print("Breakpoint y variables", flush=True)
            ui.send(F10)
            expect_value(ui, b"42")
            ui.send(F5)
            ui.wait(pending.done)
            assert pending.result() == b"42"
            ui.send(F6 + b"x")
            ui.wait(lambda: exited(pid) and request(port) is None, 8)
            time.sleep(.5)
            print(f"OK: sesión {i+1}, F9, F5, F10, continuar, detener", flush=True)


def test_attach(ui, root, port, pool):
    subprocess.run(["dotnet", "build", "--disable-build-servers", "-v:q"], cwd=root, check=True)
    external = subprocess.Popen(["dotnet", "bin/Debug/net10.0/Example.dll",
                                 "--urls", f"http://127.0.0.1:{port}"], cwd=root,
                                stdout=subprocess.DEVNULL)
    try:
        ui.wait(lambda: request(port) is not None)
        ui.send(F6 + b"a" + str(external.pid).encode() + b"\r")
        time.sleep(2)
        pending = pool.submit(query, port)
        ui.expect(b"Variables")
        expect_value(ui, b"41")
        ui.send(F5)
        ui.wait(pending.done)
        assert pending.result() == b"42"
        ui.send(F6 + b"x")
        time.sleep(1)
        assert external.poll() is None and query(port) == b"42"
        print("OK: breakpoint por PID y desconexión sin detener la API")
    finally:
        external.terminate()
        external.wait(timeout=5)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        test(Path(folder), "--attach" in sys.argv)
