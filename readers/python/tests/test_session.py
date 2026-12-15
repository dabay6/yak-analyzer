"""The reader's session with the analyzer, started as yak-analyzer starts it (yak-graph Python spec PYR-1,
PYR-3, PYR-6)."""

import json
import os
import unittest

from tests.projects import Project, session
from yak_reader import VERSION


class SessionTests(unittest.TestCase):
    def test_answers_hello_with_its_extension_and_file_names_and_reads_a_project(self):
        with Project({"app/é.py": "x = 1\n", "app/__init__.py": ""}) as project:
            output, code = session(
                [
                    {"type": "hello", "protocol": 1},
                    {"type": "read", "root": project.root, "files": ["app/é.py", "app/__init__.py"]},
                    {"type": "shutdown"},
                ]
            )

        self.assertEqual(code, 0)
        # UTF-8 bytes with `\n` line ends, whatever the platform.
        self.assertNotIn(b"\r", output)
        self.assertIn("app/é.py".encode(), output)
        lines = [json.loads(line) for line in output.decode("utf-8").splitlines()]
        self.assertEqual(
            lines[0],
            {
                "type": "hello",
                "protocols": [1],
                "name": "python",
                "version": VERSION,
                "extensions": [".py"],
                "fileNames": ["pyproject.toml", "requirements*.txt"],
            },
        )
        self.assertEqual([line["type"] for line in lines[1:]], ["file", "file", "done"])
        self.assertEqual([line["path"] for line in lines[1:3]], ["app/é.py", "app/__init__.py"])

    def test_a_read_with_no_files_fails_and_the_session_goes_on(self):
        output, code = session([{"type": "read", "root": "x"}, {"type": "hello", "protocol": 1}, {"type": "shutdown"}])
        lines = [json.loads(line) for line in output.decode("utf-8").splitlines()]

        self.assertEqual(code, 0)
        self.assertEqual(lines[0], {"type": "failed", "reason": "the read request has no root or no files"})
        self.assertEqual(lines[1]["type"], "hello")

    def test_a_line_that_is_no_message_ends_the_session_with_exit_code_1(self):
        for line in ["not json", '{"type":"other"}', "[1]"]:
            with self.subTest(line=line):
                output, code = session([line, {"type": "hello", "protocol": 1}])

                self.assertEqual(code, 1)
                self.assertEqual(output, b"")

    def test_the_input_closing_ends_the_session_well(self):
        output, code = session([])

        self.assertEqual((output, code), (b"", 0))

    def test_reading_a_project_changes_no_file_in_it_and_writes_no_bytecode(self):
        files = {
            "app/__init__.py": "",
            "app/models.py": "class User:\n    pass\n",
            "app/views.py": "from app.models import User\n",
            "pyproject.toml": '[project]\nname = "app"\n',
            "requirements.txt": "flask==3.0\n",
        }

        with Project(files) as project:
            before = project.snapshot()
            output, code = session(
                [{"type": "hello", "protocol": 1}, {"type": "read", "root": project.root, "files": list(files)}]
            )
            after = project.snapshot()

        self.assertEqual(code, 0)
        self.assertIn(b'"done"', output)
        self.assertEqual(before, after)
        self.assertFalse(any(os.path.basename(path) == "__pycache__" for path in after))


if __name__ == "__main__":
    unittest.main()
