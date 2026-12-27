"""Reading a project's files: modules by their dotted names, decoding as Python does, and a file that cannot
be read named with why while the rest is read (yak-graph Python spec PYR-2, PYR-4, PYR-5, PYF-1a, PKG-2b)."""

# cspell:ignore xbfx

import platform
import unittest

from tests.projects import facts, file_of


class ModuleTests(unittest.TestCase):
    def test_declares_each_module_by_its_dotted_name_from_the_root(self):
        messages = facts({"app/models.py": "", "app/__init__.py": "", "__init__.py": "", "src/a/b.py": ""})

        self.assertEqual(
            [file_of(messages, path)["declarations"][0]["name"] for path in messages_paths(messages)],
            ["app.models", "app", "__init__", "src.a.b"],
        )

    def test_reads_the_files_given_alone_in_the_order_given(self):
        messages = facts({"a.py": "", "b.py": "", "notes.txt": "x"}, given=["b.py", "a.py", "notes.txt"])

        self.assertEqual(messages_paths(messages), ["b.py", "a.py"])


class DecodingTests(unittest.TestCase):
    def test_decodes_a_file_in_the_encoding_it_declares(self):
        text = "# -*- coding: latin-1 -*-\nNAME = 'caf\xe9'\n".encode("latin-1")

        self.assertEqual(facts({"a.py": text})[0]["type"], "file")

    def test_honors_a_byte_order_mark(self):
        self.assertEqual(facts({"a.py": b"\xef\xbb\xbfx = 1\n"})[0]["type"], "file")

    def test_a_file_that_is_not_utf_8_and_declares_nothing_does_not_parse(self):
        [message] = facts({"a.py": "x = 'caf\xe9'\n".encode("latin-1")})

        self.assertEqual(message["type"], "unparsed")
        self.assertIn(f"(Python {platform.python_version()})", message["reason"])


class FailureTests(unittest.TestCase):
    def test_a_failure_of_any_kind_while_reading_a_file_is_that_files_and_the_rest_is_read(self):
        nested = "x = " + "-" * 200_000 + "1\n"
        messages = facts(
            {
                "syntax.py": "def broken(:\n",
                "deep.py": nested,
                "null.py": b"x = 1\x00\n",
                "good.py": "x = 1\n",
            }
        )

        self.assertEqual([m["type"] for m in messages], ["unparsed", "unparsed", "unparsed", "file"])
        self.assertTrue(messages[0]["reason"].startswith("SyntaxError: "))
        self.assertTrue(all(f"(Python {platform.python_version()})" in m["reason"] for m in messages[:3]))
        self.assertEqual(messages[3]["path"], "good.py")

    def test_a_file_whose_real_path_is_outside_the_root_is_noted_and_never_opened(self):
        messages = facts({"a.py": ""}, given=["../outside.py", "a.py"])

        self.assertEqual(
            messages[0],
            {"type": "note", "path": "../outside.py", "text": "it was not read: its real path is outside the project"},
        )
        self.assertEqual(messages[1]["path"], "a.py")


def messages_paths(messages: list[dict]) -> list[str]:
    """The paths of the `file` messages, in order."""
    return [message["path"] for message in messages if message["type"] == "file"]


if __name__ == "__main__":
    unittest.main()
