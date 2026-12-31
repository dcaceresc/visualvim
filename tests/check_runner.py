"""Integration test with a local .NET 10 API. No database or external NuGet feeds."""
import http.client
import json
import os
import re
import select
import socket
import tempfile
import time
from pathlib import Path

from check_selector import editor

F6 = b"\x1b[17~"
F8 = b"\x1b[19~"


def free_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def exited(pid):
    # POSIX signal zero only checks whether the process still exists.
    try:
        os.kill(int(pid), 0)
    except ProcessLookupError:
        return True
    return False


def request(port):
    client = http.client.HTTPConnection("127.0.0.1", port, timeout=.4)
    try:
        client.request("GET", "/")
        return client.getresponse().read()
    except (OSError, http.client.HTTPException):
        return None
    finally:
        client.close()


def fixture(folder, port):
    root = folder / "Test Api"
    (root / "Properties").mkdir(parents=True)
    (root / "NuGet.Config").write_text(
        "<configuration><packageSources><clear/></packageSources></configuration>")
    (root / "Example.csproj").write_text(
        '<Project Sdk="Microsoft.NET.Sdk.Web"><PropertyGroup>'
        '<TargetFramework>net10.0</TargetFramework><ImplicitUsings>enable</ImplicitUsings>'
        '</PropertyGroup></Project>')
    profile = {"commandName": "Project", "applicationUrl": f"http://127.0.0.1:{port}",
               "environmentVariables": {"SAMPLE": "value"}}
    (root / "Properties/launchSettings.json").write_text(json.dumps({"profiles": {"test": profile}}))
    (root / "Program.cs").write_text(
        'var app = WebApplication.CreateBuilder(args).Build();\n'
        'int broken = ;\n'
        'app.MapGet("/", () => "ok-" + Environment.GetEnvironmentVariable("SAMPLE"));\n'
        'var streaming = Task.Run(async () => { while (true) { Console.WriteLine("heartbeat"); await Task.Delay(20); } });\n'
        'File.WriteAllText("test.pid", Environment.ProcessId.ToString());\n'
        'app.Run();\n')
    return root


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


def test(folder):
    port = free_port()
    root = fixture(folder, port)
    with editor(folder, root) as fd:
        ui = Terminal(fd)
        ui.expect(b"Debug")
        ui.send(F6 + b"r")
        ui.expect(b"CS1525")
        ui.expect(b"Fall")
        assert request(port) is None
        ui.send(F8)
        ui.expect(b"broken")
        time.sleep(.3)
        ui.send(b"dd")
        time.sleep(.2)
        ui.send(F6 + b"r")
        ui.expect(b"Guardar")
        ui.send(b"\x1b")
        time.sleep(.3)
        assert "broken" in (root / "Program.cs").read_text()
        ui.send(F6 + b"r")
        ui.expect(b"Guardar")
        ui.send(b"s")
        ui.wait(lambda: request(port) == b"ok-value")
        assert "broken" not in (root / "Program.cs").read_text()
        print("OK: error, F8, guardar y ejecutar con perfil", flush=True)
        ui.send(b":echo 'KEYBOARD_OK'\r")
        ui.expect(b"KEYBOARD_OK")
        # Exercise the toolbar with the project loaded, including child cleanup.
        previous_pid = (root / "test.pid").read_text()
        ui.send(b"\x1b[<0;57;1M\x1b[<0;57;1m")
        ui.wait(lambda: request(port) is None)
        ui.wait(lambda: request(port) == b"ok-value")
        pid = (root / "test.pid").read_text()
        assert previous_pid != pid
        ui.send(b"\x1b[<0;46;1M\x1b[<0;46;1m")
        ui.wait(lambda: exited(pid) and request(port) is None)
        time.sleep(.4)
        print("OK: reiniciar y detener", flush=True)
        code = root / "Program.cs"
        good = code.read_text()
        code.write_text(good + "int missing = ;\n")
        ui.send(F6 + b"r")
        ui.expect(b"Fall")
        assert request(port) is None
        code.write_text(good)
        time.sleep(.3)
        print("OK: compilación fallida con binario previo", flush=True)
        ui.send(F6 + b"w")
        ui.wait(lambda: request(port) == b"ok-value")
        code = root / "Program.cs"
        code.write_text(code.read_text().replace("ok-", "updated-"))
        ui.wait(lambda: request(port) == b"updated-value")
        print("OK: dotnet watch", flush=True)
    assert request(port) is None
    print("OK: cierre del editor")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        test(Path(tmp))
