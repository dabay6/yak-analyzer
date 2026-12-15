"""The reader's session with the analyzer: its hello, each read, and the shutdown (yak-graph spec PROTO-1 to
PROTO-5).

Every message is one JSON object on one line, written as UTF-8 bytes ending in `\\n` whatever the
platform, and the analyzer's messages are read the same way (yak-graph Python spec PYR-3).
"""

import json
import traceback
from typing import BinaryIO, TextIO

from . import NAME, VERSION
from .project import read_project

PROTOCOL = 1
"""The protocol version the reader speaks (yak-graph spec PROTO-3)."""

EXTENSIONS = [".py"]
"""The extensions the reader reads (yak-graph Python spec PYR-6)."""

FILE_NAMES = ["pyproject.toml", "requirements*.txt"]
"""The file names the reader reads beside its extensions (yak-graph Python spec HOX-1, HOX-2a)."""


def hello() -> dict:
    """The reader's hello: the protocol versions it speaks, its name and version, and what it reads."""
    return {
        "type": "hello",
        "protocols": [PROTOCOL],
        "name": NAME,
        "version": VERSION,
        "extensions": EXTENSIONS,
        "fileNames": FILE_NAMES,
    }


def line(message: dict) -> bytes:
    """One message as the line that carries it: compact JSON, text as it is, UTF-8, ending in `\\n`."""
    return (json.dumps(message, ensure_ascii=False, separators=(",", ":")) + "\n").encode("utf-8")


def serve(source: BinaryIO, sink: BinaryIO, errors: TextIO) -> int:
    """Runs a session: answers the analyzer's hello, reads each project a `read` names, and ends on
    `shutdown` or when the input closes. A line that is not a message the protocol knows ends the
    session with a line on standard error and exit code 1."""
    for raw in source:
        if not raw.strip():
            continue

        try:
            text = raw.decode("utf-8").strip()
            message = json.loads(text)
        except ValueError as error:
            errors.write(f"a line from the analyzer is not a message: {error}\n")
            return 1

        kind = message.get("type") if isinstance(message, dict) else None

        if kind == "hello":
            send(sink, [hello()])
        elif kind == "read":
            send(sink, answer(message, errors))
        elif kind == "shutdown":
            return 0
        else:
            errors.write(f"a line from the analyzer is not a message the protocol knows: {text}\n")
            return 1

    return 0


def answer(message: dict, errors: TextIO) -> list[dict]:
    """Answers one `read`: the project's facts and `done`, or `failed` with one line saying why. A failure
    while reading one file is that file's, and never reaches here (yak-graph Python spec PYR-4)."""
    root = message.get("root")
    files = message.get("files")

    if not isinstance(root, str) or not isinstance(files, list) or not all(isinstance(f, str) for f in files):
        return [{"type": "failed", "reason": "the read request has no root or no files"}]

    try:
        return [*read_project(root, files), {"type": "done"}]
    except Exception as error:  # noqa: BLE001 - any failure outside a file's reading fails the read
        errors.write(traceback.format_exc())
        reason = (str(error).splitlines() or [""])[0] or type(error).__name__
        return [{"type": "failed", "reason": reason}]


def send(sink: BinaryIO, messages: list[dict]) -> None:
    """Writes messages to the analyzer, each on its line, and flushes them."""
    for message in messages:
        sink.write(line(message))

    sink.flush()
