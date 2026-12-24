"""Linux PTY smoke tests. Run after cargo build --locked, without a display server."""

import os
import pty
import select
import subprocess
import tempfile
import termios
import time
from pathlib import Path

EXE = Path(os.environ.get("CARGO_TARGET_DIR", "target")).resolve() / "debug/aftermath"


def exercise(args, exit_code, close_key):
    with tempfile.TemporaryDirectory() as work:
        master, slave = pty.openpty()
        termios.tcsetwinsize(slave, (26, 90))
        original = termios.tcgetattr(slave)

        def session():
            os.setsid()
            import fcntl
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        def expect(text):
            data = bytearray()
            deadline = time.monotonic() + 5
            while text not in data:
                if not select.select([master], [], [], max(0, deadline - time.monotonic()))[0]:
                    raise AssertionError(f"Missing {text!r}. Last bytes {data[-160:]!r}")
                data.extend(os.read(master, 16384))

        with subprocess.Popen(
            [EXE, *args], cwd=work, preexec_fn=session,
            stdin=slave, stdout=slave, stderr=slave,
            env={**os.environ, "TERM": "xterm-256color"},
        ) as child:
            try:
                expect(b"AFTERMATH")
                # Enter must leave the receipt responsive, even with no paths.
                os.write(master, b"\r?")
                expect(b"KEYS")
                os.write(master, b"\n?")
                expect(b"AFTERMATH")
                if args == ["--demo"]:
                    for key, text in [
                        (b"b", b"+47185920 B"), (b"b", b"+45.0 MiB"),
                        (b"G", b"11 / 11"), (b"f", b"Growth"), (b"f", b"Shrink"),
                        (b"s", b"By Path"), (b"?", b"KEYS"), (b"?", b"Shrink"),
                        (b" ", b"space play"),
                    ]:
                        os.write(master, key)
                        expect(text)
                    for height, width, marker in [
                        (8, 24, b"Resize"), (13, 38, b"CARGO"), (44, 140, b"C A R G O"),
                    ]:
                        termios.tcsetwinsize(slave, (height, width))
                        expect(marker)
                os.write(master, close_key)
                expect(b"\x1b[?1049l")
                assert child.wait(timeout=3) == exit_code
                assert termios.tcgetattr(slave) == original
            finally:
                if child.poll() is None:
                    child.kill()
                os.close(master)
                os.close(slave)


if __name__ == "__main__":
    exercise(["--demo"], 0, b"q")
    exercise(["sh", "-c", "echo test > example; exit 17"], 17, b"\x03")
    print("Terminal input, resize, exit status and restoration passed.")
