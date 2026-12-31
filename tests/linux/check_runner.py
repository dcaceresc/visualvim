"""Integration test with a local .NET 10 API. No database or external NuGet feeds."""
import tempfile
import time
from pathlib import Path

from api import exited, fixture, free_port, request, wait_for_api
from terminal import Terminal, editor

F6 = b"\x1b[17~"
F8 = b"\x1b[19~"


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
        wait_for_api(ui, port, b"ok-value")
        assert "broken" not in (root / "Program.cs").read_text()
        print("OK: error, F8, guardar y ejecutar con perfil", flush=True)
        ui.send(b":echo 'KEYBOARD_OK'\r")
        ui.expect(b"KEYBOARD_OK")
        # Exercise the toolbar with the project loaded, including child cleanup.
        previous_pid = (root / "test.pid").read_text()
        ui.send(b"\x1b[<0;57;1M\x1b[<0;57;1m")
        ui.wait(lambda: request(port) is None)
        wait_for_api(ui, port, b"ok-value")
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
        wait_for_api(ui, port, b"ok-value")
        code = root / "Program.cs"
        code.write_text(code.read_text().replace("ok-", "updated-"))
        ui.wait(lambda: request(port) == b"updated-value")
        print("OK: dotnet watch", flush=True)
    assert request(port) is None
    print("OK: cierre del editor")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        test(Path(tmp))
