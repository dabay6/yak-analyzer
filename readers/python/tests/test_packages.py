"""A project's packages: what its root's `pyproject.toml` publishes and what it and its requirements files
depend on (yak-graph Python spec PKG-1, PKG-2, PKG-2a, PKG-2b, PKG-3)."""

# cspell:ignore acmeshared

import unittest

from tests.projects import facts
from yak_reader.packages import normalized


def dependency(name: str, version_range: str | None, file: str, line: int) -> dict:
    """A dependency's message."""
    return {
        "type": "dependency",
        "ecosystem": "python",
        "name": name,
        "range": version_range,
        "file": file,
        "line": line,
    }


def of(messages: list[dict], kind: str) -> list[dict]:
    """The messages of one type."""
    return [message for message in messages if message["type"] == kind]


PUBLISHING = """\
[build-system]
requires = ["setuptools"]
build-backend = "setuptools.build_meta"

[project]
name = "acme-shared"
version = "1.2.0"
dependencies = [
    "requests>=2.31",
    "Flask[async] >=3.0; python_version >= '3.11'",
]

[project.optional-dependencies]
test = ["pytest==8.0"]
"""


class PublishedTests(unittest.TestCase):
    def test_a_project_with_a_build_system_publishes_its_name_version_and_top_level_modules(self):
        messages = facts(
            {
                "pyproject.toml": PUBLISHING,
                "src/shared/__init__.py": "",
                "src/shared/models.py": "",
                "src/tool.py": "",
                "src/space/loose.py": "",
                "tests/test_x.py": "",
            }
        )

        self.assertEqual(
            of(messages, "published"),
            [
                {
                    "type": "published",
                    "ecosystem": "python",
                    "name": "acme-shared",
                    "version": "1.2.0",
                    "file": "pyproject.toml",
                    "line": 6,
                    "modules": ["src/shared", "src/tool.py"],
                }
            ],
        )
        self.assertEqual(
            of(messages, "dependency"),
            [
                dependency("requests", ">=2.31", "pyproject.toml", 9),
                dependency("Flask", ">=3.0", "pyproject.toml", 10),
                dependency("pytest", "==8.0", "pyproject.toml", 14),
            ],
        )

    def test_top_level_modules_come_from_setuptools_where_else_src_else_the_root(self):
        where = '[build-system]\n[project]\nname = "x"\ndynamic = ["version"]\n[tool.setuptools.packages.find]\nwhere = ["lib"]\n'
        cases = [
            (where, {"lib/a/__init__.py": "", "src/b/__init__.py": "", "c.py": ""}, ["lib/a"], "dynamic"),
            ('[build-system]\n[project]\nname = "x"\n', {"src/b/__init__.py": "", "c.py": ""}, ["src/b"], None),
            ('[build-system]\n[project]\nname = "x"\n', {"src/b/loose.py": "", "c.py": ""}, ["c.py"], None),
        ]

        for pyproject, sources, modules, version in cases:
            with self.subTest(modules=modules):
                [published] = of(facts({"pyproject.toml": pyproject, **sources}), "published")

                self.assertEqual((published["modules"], published["version"]), (modules, version))

    def test_a_project_with_no_build_system_publishes_nothing_but_depends(self):
        messages = facts({"pyproject.toml": '[project]\nname = "web"\ndependencies = ["flask"]\n'})

        self.assertEqual(of(messages, "published"), [])
        self.assertEqual(of(messages, "dependency"), [dependency("flask", None, "pyproject.toml", 3)])

    def test_a_pyproject_with_no_project_table_is_noted_with_its_build_backend(self):
        poetry = '[tool.poetry]\nname = "x"\n[build-system]\nbuild-backend = "poetry.core.masonry.api"\n'

        self.assertEqual(
            facts({"pyproject.toml": poetry}),
            [
                {
                    "type": "note",
                    "path": "pyproject.toml",
                    "text": "its package and dependencies were not read: it has no [project] table "
                    "(build backend: poetry.core.masonry.api)",
                }
            ],
        )

    def test_only_the_roots_pyproject_is_read_and_one_that_does_not_parse_is_said(self):
        messages = facts({"tools/pyproject.toml": PUBLISHING, "pyproject.toml": "[project\n"})

        self.assertEqual(messages[0]["text"], "only the project root's pyproject.toml is read")
        self.assertEqual(messages[1]["type"], "unparsed")


class RequirementsTests(unittest.TestCase):
    def test_reads_each_requirement_with_its_range_past_options_markers_hashes_and_extras(self):
        text = (
            "# pinned\n"
            "Flask==3.0.0  # web\n"
            "--index-url https://example.invalid/simple\n"
            "requests[socks] >= 2.0, < 3 ; python_version >= '3.11' \\\n"
            "    --hash=sha256:abc\n"
            "-c constraints.txt\n"
            "gunicorn\n"
        )

        self.assertEqual(
            of(facts({"app/requirements.txt": text}), "dependency"),
            [
                dependency("Flask", "==3.0.0", "app/requirements.txt", 2),
                dependency("requests", ">= 2.0, < 3", "app/requirements.txt", 4),
                dependency("gunicorn", None, "app/requirements.txt", 7),
            ],
        )

    def test_follows_an_include_inside_the_project_once_and_not_outside_it(self):
        messages = facts(
            {
                "requirements.txt": "-r base/common.txt\n--requirement=../outside.txt\n-r missing.txt\nflask\n",
                "base/common.txt": "-r ../requirements.txt\nrequests\n",
            },
            given=["requirements.txt"],
        )

        self.assertEqual(
            of(messages, "dependency"),
            [dependency("requests", None, "base/common.txt", 2), dependency("flask", None, "requirements.txt", 4)],
        )
        self.assertEqual(
            of(messages, "note"),
            [
                {
                    "type": "note",
                    "path": "requirements.txt",
                    "text": "an include outside the project was not followed: ../outside.txt; "
                    "an include that is not a file of the project was not followed: missing.txt",
                }
            ],
        )

    def test_an_editable_path_or_url_requirement_depends_on_the_name_it_gives_and_else_is_noted_once(self):
        text = (
            "-e ../shared\n"
            "-e git+https://example.invalid/acme/tools.git#egg=acme_tools\n"
            "shared @ file:../shared\n"
            "./local/pkg\n"
            "flask==\n"
            "!!!\n"
        )
        messages = facts({"requirements-dev.txt": text})

        self.assertEqual(
            of(messages, "dependency"),
            [
                dependency("acme_tools", None, "requirements-dev.txt", 2),
                dependency("shared", None, "requirements-dev.txt", 3),
            ],
        )
        self.assertEqual(
            of(messages, "note")[0]["text"],
            "a path or URL requirement names no package, so nothing is depended on through it; "
            "a line could not be read and was skipped",
        )


class NormalizingTests(unittest.TestCase):
    def test_normalizes_a_name_as_pep_503_does(self):
        self.assertEqual(normalized("Acme_Shared..Models"), "acme-shared-models")
        self.assertNotEqual(normalized("acme-shared"), normalized("acmeshared"))


if __name__ == "__main__":
    unittest.main()
