"""What a Python file's names, attributes and imports resolve to, and the relations of its classes (yak-graph
Python spec PYF-2, PYF-3, PYF-8)."""

import sys
import unittest

from tests.projects import facts, file_of


def references(files: dict[str, str], path: str) -> list[dict]:
    """A file's references."""
    return file_of(facts(files), path).get("references", [])


def exact(name: str, full: str, line: int, within: str | None = None) -> dict:
    """A reference to a symbol of the project."""
    found: dict = {} if within is None else {"within": within}
    found.update({"to": {"name": name, "full": full}, "line": line})

    return found


def outside(name: str, module: str, package: str | None, line: int, within: str | None = None) -> dict:
    """A reference to something outside the project, through an import."""
    found: dict = {} if within is None else {"within": within}
    to = {"name": name, "module": module}

    if package is not None:
        to["package"] = package

    found.update({"to": to, "line": line})

    return found


def unresolved(name: str, line: int, within: str | None = None) -> dict:
    """A reference the reader could not resolve."""
    found: dict = {} if within is None else {"within": within}
    found.update({"to": {"name": name}, "line": line})

    return found


class ImportTests(unittest.TestCase):
    def test_an_absolute_import_resolves_under_the_files_folder_the_folders_above_and_the_roots_src(self):
        files = {
            "app/views.py": "import helpers\nfrom models import User\nimport shared.tools as tools\n\ntools.run\nUser\n",
            "app/helpers.py": "",
            "models.py": "class User:\n    pass\n",
            "src/shared/__init__.py": "",
            "src/shared/tools.py": "def run():\n    pass\n",
        }

        self.assertEqual(
            references(files, "app/views.py"),
            [
                exact("helpers", "app.helpers", 1),
                exact("models.User", "models.User", 2),
                exact("shared.tools", "src.shared.tools", 3),
                exact("tools.run", "src.shared.tools.run", 5),
                exact("User", "models.User", 6),
            ],
        )

    def test_a_module_found_under_two_folders_or_also_in_the_standard_library_has_several_candidates(self):
        files = {
            "app/jobs.py": "import common\nimport email\n",
            "app/common.py": "",
            "common.py": "",
            "app/email/__init__.py": "",
        }

        self.assertEqual(
            references(files, "app/jobs.py"),
            [
                {"to": {"name": "common"}, "line": 1, "candidates": ["app.common", "common"]},
                {"to": {"name": "email"}, "line": 2, "candidates": ["app.email"]},
            ],
        )

    def test_a_relative_import_resolves_from_the_files_package_and_one_leading_nowhere_is_unresolved(self):
        files = {
            "app/api/views.py": "from . import forms\nfrom ..models import User\nfrom .missing import x\nfrom .... import y\n",
            "app/api/forms.py": "",
            "app/models.py": "class User:\n    pass\n",
        }

        self.assertEqual(
            references(files, "app/api/views.py"),
            [
                exact(".forms", "app.api.forms", 1),
                exact("..models.User", "app.models.User", 2),
                unresolved(".missing.x", 3),
                unresolved("....y", 4),
            ],
        )

    def test_an_import_found_in_no_folder_is_outside_named_with_the_standard_library_a_dependency_or_none(self):
        files = {
            "requirements.txt": "Flask-Login==0.6\nPyYAML\n",
            "app.py": "import os.path\nfrom flask_login import login_user\nimport yaml\n\nos.path.join\nlogin_user\n",
        }

        self.assertEqual(
            references(files, "app.py"),
            [
                outside("os.path", "os.path", "stdlib", 1),
                outside("flask_login.login_user", "flask_login", "Flask-Login", 2),
                # The import's name is never guessed into a package's name.
                outside("yaml", "yaml", None, 3),
                outside("os.path.join", "os", "stdlib", 5),
                outside("flask_login.login_user", "flask_login", "Flask-Login", 6),
            ],
        )

    def test_a_member_of_a_module_also_in_the_standard_library_or_given_by_an_outside_star_import_is_not_counted(self):
        files = {
            "app/jobs.py": "import json\nfrom app import helpers\n\njson.dumps\njson.mine\nhelpers.walk\nhelpers.gone\n",
            "app/json.py": "def mine():\n    pass\n",
            "app/helpers.py": "from os import *\n",
        }
        found = references(files, "app/jobs.py")

        self.assertEqual(
            found[2:],
            [
                # The standard library's `json` may be the one loaded, so its `dumps` is no unresolved name.
                {"to": {"name": "json.mine"}, "line": 5, "candidates": ["app.json.mine"]},
                outside("os.walk", "os", "stdlib", 6),
                outside("os.gone", "os", "stdlib", 7),
            ],
        )

    def test_a_built_in_used_where_only_an_outside_star_import_could_give_it_is_the_built_in(self):
        files = {"app/views.py": "from flask import *\n\nlen\nrender\n"}

        self.assertEqual(
            references(files, "app/views.py")[1:],
            [{"to": {"name": "len", "package": "stdlib"}, "line": 3}, outside("flask.render", "flask", None, 4)],
        )

    def test_a_built_in_s_name_a_later_star_import_of_the_project_gives_is_the_project_s(self):
        files = {
            "app/views.py": "from flask import *\nfrom app.util import *\n\nlen\n",
            "app/util.py": "def len(items):\n    pass\n",
        }

        self.assertEqual(references(files, "app/views.py")[2:], [exact("len", "app.util.len", 4)])

    def test_a_built_in_s_name_as_a_member_of_a_module_an_outside_star_import_gives_is_not_counted(self):
        files = {
            "app/jobs.py": "from app import helpers\nfrom app.helpers import len\n\nhelpers.len\n",
            "app/helpers.py": "from os import *\n",
        }

        self.assertEqual(
            references(files, "app/jobs.py"),
            [
                exact("app.helpers", "app.helpers", 1),
                outside("os.len", "os", "stdlib", 2),
                outside("os.len", "os", "stdlib", 4),
            ],
        )

    def test_a_star_import_of_a_module_also_in_the_standard_library_gives_its_names(self):
        files = {
            "app/jobs.py": "from string import *\n\nFailed\nOther\n",
            "string.py": "class Failed(Exception):\n    pass\n",
        }

        self.assertEqual(
            references(files, "app/jobs.py")[1:],
            [{"to": {"name": "Failed"}, "line": 3, "candidates": ["string.Failed"]}],
        )

    def test_a_namespace_package_is_no_module_but_holds_modules(self):
        files = {"app.py": "import space\nfrom space import loose\n", "space/loose.py": ""}

        self.assertEqual(references(files, "app.py"), [exact("space.loose", "space.loose", 2)])

    def test_a_name_imported_in_two_places_has_each_as_a_candidate(self):
        files = {
            "app/jobs.py": "try:\n    from app.fast import run\nexcept ImportError:\n    from app.slow import run\n\nrun\n",
            "app/fast.py": "def run():\n    pass\n",
            "app/slow.py": "def run():\n    pass\n",
        }

        self.assertEqual(
            references(files, "app/jobs.py")[-1],
            {"to": {"name": "run"}, "line": 6, "candidates": ["app.fast.run", "app.slow.run"]},
        )

    def test_follows_a_name_a_package_imports_and_a_star_import(self):
        files = {
            "app/__init__.py": "from .models import User\n",
            "app/models.py": "class User:\n    pass\n",
            "app/views.py": "from app import User\nfrom app.models import *\n\nUser\n",
        }

        self.assertEqual(
            references(files, "app/views.py"),
            [
                exact("app.User", "app.models.User", 1),
                exact("app.models", "app.models", 2),
                exact("User", "app.models.User", 4),
            ],
        )


class NameTests(unittest.TestCase):
    def test_a_use_is_in_its_function_method_or_class_and_a_decorators_in_what_it_decorates(self):
        files = {
            "app/jobs.py": (
                "from app.tools import mark, Base, size\n\n\n"
                "@mark\n"
                "def run(limit=size):\n"
                "    def inner():\n"
                "        return mark\n"
                "    return inner\n\n\n"
                "class Job(Base):\n"
                "    kind = size\n\n"
                "    def go(self):\n"
                "        return mark\n"
            ),
            "app/tools.py": "def mark(f):\n    return f\nclass Base:\n    pass\nsize = 1\n",
        }
        found = references(files, "app/jobs.py")

        self.assertEqual(
            found[3:],
            [
                exact("mark", "app.tools.mark", 4, "app.jobs.run"),
                exact("size", "app.tools.size", 5, "app.jobs.run"),
                # A function nested in a function is part of it.
                exact("mark", "app.tools.mark", 7, "app.jobs.run"),
                exact("Base", "app.tools.Base", 11, "app.jobs.Job"),
                exact("size", "app.tools.size", 12, "app.jobs.Job"),
                exact("mark", "app.tools.mark", 15, "app.jobs.Job.go"),
            ],
        )

    def test_a_builtin_is_outside_named_with_the_standard_library_and_an_unknown_name_is_unresolved(self):
        files = {"app.py": "def run(items):\n    print(len(items), __name__, missing)\n"}

        self.assertEqual(
            references(files, "app.py"),
            [
                {"within": "app.run", "to": {"name": "print", "package": "stdlib"}, "line": 2},
                {"within": "app.run", "to": {"name": "len", "package": "stdlib"}, "line": 2},
                # A use passed to a call names the call and its position.
                {**unresolved("missing", 2, "app.run"), "call": {"call": {"name": "print"}, "position": 2}},
            ],
        )

    def test_a_local_name_shadows_the_modules_and_a_class_body_is_not_seen_from_its_methods(self):
        files = {
            "app.py": (
                "limit = 1\n\n"
                "def run(limit):\n"
                "    return limit\n\n"
                "class Job:\n"
                "    limit = 2\n\n"
                "    def go(self):\n"
                "        return limit\n"
            )
        }

        self.assertEqual(references(files, "app.py"), [exact("limit", "app.limit", 10, "app.Job.go")])

    def test_an_attribute_of_a_module_or_class_is_one_use_and_a_missing_member_is_unresolved(self):
        files = {
            "app/views.py": "import app.models as models\n\nmodels.Config.BASE\nmodels.Config.GONE\nmodels.gone\n",
            "app/models.py": "class Config:\n    BASE = '/api'\n",
        }

        self.assertEqual(
            references(files, "app/views.py"),
            [
                exact("app.models", "app.models", 1),
                exact("models.Config.BASE", "app.models.Config.BASE", 3),
                unresolved("models.Config.GONE", 4),
                unresolved("models.gone", 5),
            ],
        )

    @unittest.skipIf(sys.version_info < (3, 12), "type parameters and `type` aliases are Python 3.12 syntax")
    def test_a_type_parameter_and_a_type_alias_are_bound_where_they_are_used(self):
        files = {
            "app.py": (
                "class Base:\n"
                "    pass\n"
                "type Pair[T] = tuple[T, T]\n"
                "class Box[T: Base](list[T]):\n"
                "    def get(self) -> T:\n"
                "        item: T = self[0]\n"
                "        return item\n"
                "def first[T, *Ts, **P](items: list[T]) -> T:\n"
                "    return items[0]\n"
                "value: Pair[int] = (1, 2)\n"
            )
        }

        self.assertEqual(
            references(files, "app.py"),
            [
                {"to": {"name": "tuple", "package": "stdlib"}, "line": 3},
                exact("Base", "app.Base", 4, "app.Box"),
                {"within": "app.Box", "to": {"name": "list", "package": "stdlib"}, "line": 4},
                {"within": "app.first", "to": {"name": "list", "package": "stdlib"}, "line": 8},
                exact("Pair", "app.Pair", 10),
                {"to": {"name": "int", "package": "stdlib"}, "line": 10},
            ],
        )


class RelationTests(unittest.TestCase):
    def test_a_class_extends_each_base_class_of_the_project(self):
        files = {
            "app/models.py": "from app.base import Base\nimport abc\n\nclass User(Base, abc.ABC):\n    pass\n",
            "app/base.py": "class Base:\n    pass\n",
        }

        self.assertEqual(
            file_of(facts(files), "app/models.py")["relations"],
            [{"from": "app.models.User", "to": {"name": "Base", "full": "app.base.Base"}}],
        )

    def test_a_base_class_given_type_arguments_is_followed(self):
        files = {
            "app/repos.py": (
                "from typing import Generic, TypeVar\n"
                "\n"
                'T = TypeVar("T")\n'
                "\n"
                "\n"
                "class Repository(Generic[T]):\n"
                "    def find(self):\n"
                "        pass\n"
                "\n"
                "\n"
                "class Users(Repository[int]):\n"
                "    def load(self):\n"
                "        self.find()\n"
            ),
        }
        found = file_of(facts(files), "app/repos.py")

        self.assertEqual(
            found["relations"],
            [{"from": "app.repos.Users", "to": {"name": "Repository", "full": "app.repos.Repository"}}],
        )
        self.assertIn(exact("self.find", "app.repos.Repository.find", 13, "app.repos.Users.load"), found["references"])


if __name__ == "__main__":
    unittest.main()
