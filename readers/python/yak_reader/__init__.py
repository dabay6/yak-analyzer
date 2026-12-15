"""yak-analyzer's reader of Python: it reads `.py` files, `pyproject.toml` and requirements files from
their source alone, and hands the analyzer what they declare and use (yak-graph Python spec PYR-1).

It uses the standard library only, never runs the project's code, writes nothing and uses no network.
"""

NAME = "python"
"""The reader's name in its hello."""

VERSION = "0.1.0"  # x-release-please-version
"""The reader's version, which release-please keeps (yak-graph Python spec REL-1)."""
