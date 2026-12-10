"""What a Python file declares (yak-graph Python spec PYF-1, PYF-1a), and which names are bound once (the
spec's Terms)."""

import ast
import textwrap
import unittest

from tests.projects import facts, file_of
from yak_reader.scopes import scopes_of
from yak_reader.symbols import Index


def declared(files: dict[str, str], path: str) -> list[tuple]:
    """A file's declarations, each as its kind, full name and line."""
    found = []

    for declaration in file_of(facts(files), path)["declarations"]:
        outer = declaration.get("within") or declaration.get("namespace")
        full = f"{outer}.{declaration['name']}" if outer else declaration["name"]
        found.append((declaration["kind"], full, declaration["line"]))

    return found


MODELS = """\
from dataclasses import dataclass
import os

BASE = "/api"
COUNT = 1
COUNT = 2
total = 0
total += 1
for item in []:
    pass
first, second = 1, 2


def helper():
    def inner():
        pass

    class Local:
        pass


class User:
    table = "users"

    class Meta:
        ordering = "name"

    def __init__(self, client):
        self.client = client
        self.name: str = ""

    def save(self):
        self.saved = True
        self.client = None

    @property
    def label(self):
        return self.name

    @label.setter
    def label(self, value):
        self.name = value


@dataclass
class Item:
    sku: str
    price: int = 0


if os.name == "nt":
    def run():
        pass
else:
    def run():
        pass
"""


class DeclarationTests(unittest.TestCase):
    def test_declares_modules_classes_functions_methods_names_and_instance_attributes(self):
        self.assertEqual(
            declared({"app/models.py": MODELS}, "app/models.py"),
            [
                ("module", "app.models", 1),
                ("member", "app.models.BASE", 4),
                ("member", "app.models.COUNT", 5),
                ("member", "app.models.total", 7),
                ("member", "app.models.item", 9),
                ("member", "app.models.first", 11),
                ("member", "app.models.second", 11),
                ("function", "app.models.helper", 14),
                ("type", "app.models.User", 22),
                ("member", "app.models.User.table", 23),
                ("type", "app.models.User.Meta", 25),
                ("member", "app.models.User.Meta.ordering", 26),
                ("member", "app.models.User.__init__", 28),
                ("member", "app.models.User.client", 29),
                ("member", "app.models.User.name", 30),
                ("member", "app.models.User.save", 32),
                ("member", "app.models.User.saved", 33),
                # A getter and its setter are one symbol, at the first `def`'s line.
                ("member", "app.models.User.label", 37),
                ("type", "app.models.Item", 46),
                ("member", "app.models.Item.sku", 47),
                ("member", "app.models.Item.price", 48),
                # A `def` in each branch is one function.
                ("function", "app.models.run", 52),
            ],
        )

    def test_a_module_level_symbol_has_the_module_as_its_namespace_and_a_member_its_owner_as_within(self):
        declarations = file_of(
            facts({"app/__init__.py": "def go():\n    pass\nX = 1\nclass A:\n    y = 2\n"}), "app/__init__.py"
        )["declarations"]

        self.assertEqual(
            declarations,
            [
                {"kind": "module", "name": "app", "line": 1},
                {"kind": "function", "name": "go", "namespace": "app", "line": 1},
                {"kind": "member", "name": "X", "within": "app", "line": 3},
                {"kind": "type", "name": "A", "namespace": "app", "line": 4},
                {"kind": "member", "name": "y", "within": "app.A", "line": 5},
            ],
        )

    def test_an_imported_name_is_not_declared_unless_it_is_also_assigned_and_then_at_its_first_binding(self):
        self.assertEqual(
            declared({"a.py": "import os\nfrom x import y\ny = 1\n"}, "a.py"),
            [("module", "a", 1), ("member", "a.y", 2)],
        )

    def test_a_member_each_body_of_a_class_given_twice_gives_is_one_symbol_at_its_first_line(self):
        source = (
            "if flag:\n"  # 1
            "    class Shape:\n"  # 2
            "        def area(self):\n"  # 3
            "            pass\n"  # 4
            "else:\n"  # 5
            "    class Shape:\n"  # 6
            "        def area(self):\n"  # 7
            "            pass\n"  # 8
        )
        index = Index()
        index.add("a.py", ast.parse(source))
        symbol = index.symbols["a.Shape.area"]
        defs = [node for node in ast.walk(index.modules["a.py"].tree) if isinstance(node, ast.FunctionDef)]

        self.assertEqual(symbol.line, 3)
        self.assertEqual([node.lineno for node in symbol.nodes], [3, 7])
        self.assertEqual([index.node_symbols[id(node)] for node in defs], [symbol, symbol])
        self.assertEqual(
            declared({"a.py": source}, "a.py"),
            [("module", "a", 1), ("type", "a.Shape", 2), ("member", "a.Shape.area", 3)],
        )

    def test_a_name_the_bodies_of_a_class_given_twice_give_in_different_ways_is_one_symbol_of_the_first(self):
        source = (
            "if flag:\n"  # 1
            "    class Shape:\n"  # 2
            "        def area(self):\n"  # 3
            "            pass\n"  # 4
            "else:\n"  # 5
            "    class Shape:\n"  # 6
            "        class area:\n"  # 7
            "            pass\n"  # 8
        )
        index = Index()
        index.add("a.py", ast.parse(source))
        symbol = index.symbols["a.Shape.area"]

        self.assertIs(index.symbols["a.Shape"].members["area"], symbol)
        self.assertEqual((symbol.kind, symbol.line, [node.lineno for node in symbol.nodes]), ("member", 3, [3]))
        self.assertEqual(
            declared({"a.py": source}, "a.py"),
            [("module", "a", 1), ("type", "a.Shape", 2), ("member", "a.Shape.area", 3)],
        )


class BoundOnceTests(unittest.TestCase):
    def once(self, source: str, name: str, function: bool = False) -> bool:
        """Whether a name is bound once in a module, or in its first function."""
        tree = ast.parse(textwrap.dedent(source))
        scopes = scopes_of(tree)
        scope = scopes.module

        if function:
            scope = scopes.of(next(node for node in tree.body if isinstance(node, ast.FunctionDef)))

        return scope.once(name) is not None

    def test_one_binding_of_each_kind_is_once(self):
        cases = [
            ("x = 1", "x"),
            ("x: int = 1", "x"),
            ("def x(): pass", "x"),
            ("class x: pass", "x"),
            ("import x", "x"),
            ("import x.y", "x"),
            ("from m import y as x", "x"),
            ("with open('f') as x: pass", "x"),
            ("if a:\n    x = 1", "x"),
        ]

        for source, name in cases:
            with self.subTest(source=source):
                self.assertTrue(self.once(source, name))

        self.assertTrue(self.once("def f(x):\n    return x", "x", function=True))

    def test_a_second_binding_or_a_spoiling_one_anywhere_is_not_once(self):
        cases = [
            "x = 1\nx = 2",
            "if a:\n    x = 1\nelse:\n    x = 2",
            "try:\n    import x\nexcept ImportError:\n    import y as x",
            "x = 1\nfor x in []: pass",
            "x = 1\n[x for x in []]\n(x := 2)",
            "x = 1\nx += 1",
            "x = 1\ndel x",
            "x = 1\ntry: pass\nexcept E as x: pass",
            "x, y = 1, 2",
            "x = 1\ndef f():\n    global x\n    x = 2",
            "x = 1\nmatch v:\n    case [x]: pass",
            "x = 1\nglobal x",
        ]

        for source in cases:
            with self.subTest(source=source):
                self.assertFalse(self.once(source, "x"))

    def test_a_name_only_read_inside_a_tuple_for_or_with_target_stays_once(self):
        cases = [
            "x = []\nx[0], x[1] = x[1], x[0]",
            "x = f()\nx.a, x.b = 1, 2",
            "x = {}\nfor x['k'] in []: pass",
            "x = f()\nwith g() as (x.a, y): pass",
            "x = []\ni = 0\na, *x[i:] = 1, 2",
        ]

        for source in cases:
            with self.subTest(source=source):
                self.assertTrue(self.once(source, "x"))

    def test_an_imported_module_assigned_through_in_a_tuple_target_is_not_declared(self):
        self.assertEqual(
            declared({"a.py": "import config\nconfig.a, config.b = 1, 2\n"}, "a.py"),
            [("module", "a", 1)],
        )

    def test_a_comprehensions_own_target_does_not_spoil_the_modules_name(self):
        self.assertTrue(self.once("x = 1\n[x for x in []]", "x"))

    def test_a_function_reading_a_modules_name_through_global_without_binding_it_does_not_spoil_it(self):
        self.assertTrue(self.once("x = 1\ndef f():\n    global x\n    return x", "x"))


if __name__ == "__main__":
    unittest.main()
