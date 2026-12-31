"""Terminal navigation and concurrent file edits in a disposable workspace."""
import tempfile
import time
from pathlib import Path

from check_runner import Terminal
from check_selector import editor, resize

F1, F3, F7 = b"\x1bOP", b"\x1bOR", b"\x1b[18~"


def click(x, y):
    point = f"\x1b[<0;{x};{y}".encode()
    return point + b"M" + point + b"m"


def test(folder):
    root = folder / "workspace"
    root.mkdir()
    first = root / "alpha.txt"
    first.write_text("FIRST_LINE\nuniqueNeedle\n")
    second = root / "beta file.txt"
    second.write_text("SECOND_LINE\n")
    with editor(folder, root) as fd:
        ui = Terminal(fd)
        ui.expect(b"Explorador")
        ui.expect(b"Col")
        ui.send(click(5, 4))
        ui.expect(b"FIRST_LINE")
        ui.send(F3 + b"beta")
        ui.expect(b"beta file.txt")
        ui.send(b"\r")
        ui.expect(b"SECOND_LINE")
        ui.send(F7 + b"uniqueNeedle")
        ui.expect(b"alpha.txt:2")
        ui.send(b"\r")
        # The preview also contains the match. Wait for the editor cursor.
        ui.expect(b"uniqueNeedle")
        ui.expect(b"\x1b[?25h")
        ui.send(b":call writefile([expand('%:t'), string(line('.'))], 'position')\r")
        ui.wait(lambda: (root / "position").exists() and (root / "position").stat().st_size > 0)
        assert (root / "position").read_text().splitlines() == ["alpha.txt", "2"]
        ui.send(click(44, 3))
        ui.expect(b"SECOND_LINE")
        ui.send(click(29, 3))
        ui.expect(b"FIRST_LINE")
        first.write_text("EXTERNAL_VERSION\n")
        ui.expect(b"EXTERNAL_VERSION")
        ui.send(b"ggIlocal_change \x1b")
        # A PTY may deliver the inserted text in several incremental redraws.
        ui.send(b":call writefile([getline(1)], 'edited')\r")
        ui.wait(lambda: (root / "edited").exists() and (root / "edited").stat().st_size > 0)
        assert (root / "edited").read_text() == "local_change EXTERNAL_VERSION\n"
        time.sleep(.2)
        first.write_text("ON_DISK\n")
        ui.expect(b"! Comparar")
        ui.send(click(43, 3))
        ui.expect(b"ON_DISK")
        ui.send(b"q")
        time.sleep(.2)
        ui.send(click(51, 3))
        ui.expect(b"Guarda los cambios")
        ui.send(b":call writefile(getline(1, '$'), 'copy')\r")
        ui.wait(lambda: (root / "copy").exists() and (root / "copy").stat().st_size > 0)
        assert (root / "copy").read_text() == "local_change EXTERNAL_VERSION\n"
        assert first.read_text() == "ON_DISK\n"
        resize(fd, 55, 16)
        time.sleep(.4)
        ui.send(F1)
        ui.expect(b"Explorador")
        (root / "added.txt").write_text("new\n")
        ui.expect(b"added.txt")
        ui.send(b"\x1b")
        time.sleep(.2)
    print("OK: árbol, pestañas, búsquedas, recarga, comparación y panel estrecho")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        test(Path(tmp))
