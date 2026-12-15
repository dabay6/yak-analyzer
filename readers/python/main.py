"""The Python reader's program: one session with the analyzer on standard input and output.

yak-analyzer starts it as `<python> -I -S -B -X utf8 main.py` (yak-graph Python spec PYR-3). `-I` leaves
this file's folder off the import path, so it puts that folder, and no other, there itself.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from yak_reader.protocol import serve  # noqa: E402 - the import path is set just above

if __name__ == "__main__":
    sys.exit(serve(sys.stdin.buffer, sys.stdout.buffer, sys.stderr))
