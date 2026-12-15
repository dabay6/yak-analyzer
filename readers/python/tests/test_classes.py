"""A method call resolved by working out its receiver's class, the candidates of one whose class is unknown,
and a method's override (yak-graph Python spec PYF-6, PYF-7, PYF-8)."""

import unittest

from tests.projects import facts, file_of

MODELS = """\
from typing import Optional


class Base:
    def save(self):
        pass

    def close(self):
        pass


class User(Base):
    def save(self):
        super().save()

    def load(self):
        self.save()


class Item(Base):
    def save(self):
        pass

    def price(self):
        pass


class Client:
    def send(self):
        pass


def make() -> "User":
    return User()


def build():
    return Item()
"""


def uses(source: str) -> list[tuple]:
    """The references of `app/jobs.py`, with the models above beside it, each as its name, what it resolves to
    (a full name, the candidates, or how it is outside the project) and its line, imports left out."""
    files = {"app/models.py": MODELS, "app/jobs.py": "from app.models import *\nimport requests\n" + source}
    found = []

    for reference in file_of(facts(files), "app/jobs.py").get("references", []):
        if reference["line"] <= 2:
            continue

        to = reference["to"]
        resolved = to.get("full") or reference.get("candidates") or to.get("package") or to.get("module")
        found.append((to["name"], resolved, reference["line"]))

    return found


class ClassOfTests(unittest.TestCase):
    def test_self_resolves_through_the_class_and_its_base_classes(self):
        files = {"app/models.py": MODELS}
        references = file_of(facts(files), "app/models.py")["references"]

        self.assertIn(
            {"within": "app.models.User.save", "to": {"name": "save", "full": "app.models.Base.save"}, "line": 14},
            references,
        )
        self.assertIn(
            {"within": "app.models.User.load", "to": {"name": "self.save", "full": "app.models.User.save"}, "line": 17},
            references,
        )

    def test_each_way_of_working_out_a_receivers_class(self):
        source = (
            "user = User()\n"  # 3
            "user.load()\n"  # 4
            "def run(item: Item, other: Optional['User'], third: Item | None):\n"  # 5
            "    item.price()\n"  # 6
            "    other.load()\n"  # 7
            "    third.price()\n"  # 8
            "    made = make()\n"  # 9
            "    made.load()\n"  # 10
            "    built = build()\n"  # 11
            "    built.price()\n"  # 12
            "class Service:\n"  # 13
            "    def __init__(self):\n"  # 14
            "        self.client = Client()\n"  # 15
            "    def go(self):\n"  # 16
            "        self.client.send()\n"  # 17
        )

        self.assertEqual(
            [use for use in uses(source) if use[0].endswith(("load", "price", "send"))],
            [
                ("user.load", "app.models.User.load", 4),
                ("item.price", "app.models.Item.price", 6),
                ("other.load", "app.models.User.load", 7),
                ("third.price", "app.models.Item.price", 8),
                ("made.load", "app.models.User.load", 10),
                ("built.price", "app.models.Item.price", 12),
                ("self.client.send", "app.models.Client.send", 17),
            ],
        )

    def test_attributes_a_method_assigns_through_self_in_a_tuple_target_are_declared_and_resolve(self):
        source = (
            "class Pair:\n"  # 3
            "    def __init__(self, left, right):\n"  # 4
            "        self.left, self.right = left, right\n"  # 5
            "    def go(self):\n"  # 6
            "        return self.left\n"  # 7
        )

        self.assertEqual(uses(source), [("self.left", "app.jobs.Pair.left", 7)])

    def test_attributes_a_method_assigns_through_self_by_with_for_or_augmented_assignment_are_declared(self):
        source = (
            "class Counter:\n"  # 3
            "    def run(self, items):\n"  # 4
            "        with items as self.handle:\n"  # 5
            "            pass\n"  # 6
            "        for self.item in items:\n"  # 7
            "            pass\n"  # 8
            "        self.count += 1\n"  # 9
            "    def go(self):\n"  # 10
            "        return self.handle, self.item, self.count\n"  # 11
        )

        self.assertEqual(
            [use for use in uses(source) if use[2] == 11],
            [
                ("self.handle", "app.jobs.Counter.handle", 11),
                ("self.item", "app.jobs.Counter.item", 11),
                ("self.count", "app.jobs.Counter.count", 11),
            ],
        )

    def test_a_member_on_no_class_of_a_known_class_is_unresolved_unless_a_base_is_outside(self):
        source = (
            "class Session(requests.Session):\n"  # 3
            "    pass\n"  # 4
            "def run():\n"  # 5
            "    User().fly()\n"  # 6
            "    Session().get()\n"  # 7
            "    User().__class__\n"  # 8
        )

        self.assertEqual(
            [use for use in uses(source) if use[1] != "app.models.User" and use[0] != "Session"],
            [
                ("requests.Session", "requests", 3),
                ("fly", None, 6),
                ("requests.Session.get", "requests", 7),
                # What every class has from Python itself is outside the project.
                ("object.__class__", "stdlib", 8),
            ],
        )


class CandidateTests(unittest.TestCase):
    def test_a_method_on_a_value_of_unknown_class_has_every_class_with_it_as_a_candidate(self):
        source = "def run(thing):\n    thing.save()\n"

        self.assertEqual(
            uses(source),
            [("thing.save", ["app.models.Base.save", "app.models.Item.save", "app.models.User.save"], 4)],
        )

    def test_another_method_called_on_the_same_name_narrows_the_candidates(self):
        source = "def run(thing):\n    thing.save()\n    thing.price()\n"

        self.assertEqual(
            uses(source),
            [("thing.save", ["app.models.Item.save"], 4), ("thing.price", ["app.models.Item.price"], 5)],
        )

    def test_an_inherited_method_is_the_bases_named_once(self):
        source = "def run(thing):\n    thing.close()\n"

        self.assertEqual(uses(source), [("thing.close", ["app.models.Base.close"], 4)])

    def test_a_method_on_a_literal_a_builtins_result_or_an_external_import_is_outside_and_no_candidate(self):
        source = "def run(items):\n    ', '.join(items)\n    len(items).save()\n    requests.get('/x').save()\n"

        self.assertEqual(
            uses(source),
            [
                ("join", "stdlib", 4),
                ("len", "stdlib", 5),
                ("save", "stdlib", 5),
                ("requests.get", "requests", 6),
                ("requests.get.save", "requests", 6),
            ],
        )

    def test_a_method_no_class_of_the_project_has_names_nothing(self):
        self.assertEqual(uses("def run(thing):\n    thing.items()\n"), [])


class OverrideTests(unittest.TestCase):
    def test_a_method_overrides_the_nearest_base_classes_method_of_its_name(self):
        relations = file_of(facts({"app/models.py": MODELS}), "app/models.py")["relations"]

        self.assertEqual(
            relations,
            [
                {"from": "app.models.User", "to": {"name": "Base", "full": "app.models.Base"}},
                {"from": "app.models.User.save", "to": {"name": "Base.save", "full": "app.models.Base.save"}},
                {"from": "app.models.Item", "to": {"name": "Base", "full": "app.models.Base"}},
                {"from": "app.models.Item.save", "to": {"name": "Base.save", "full": "app.models.Base.save"}},
            ],
        )


if __name__ == "__main__":
    unittest.main()
