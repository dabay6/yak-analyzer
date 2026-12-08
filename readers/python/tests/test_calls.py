"""A Python call's name, its arguments' string values and its receiver chain, a decorator as a call, and the
calls Flask, FastAPI, `requests` and `httpx` code makes (yak-graph Python spec PYF-2, PYF-2a, PYF-4, PYF-5,
PYF-9, CALL-1)."""

import unittest

from tests.projects import facts, file_of


def strings(files: dict[str, str], path: str) -> list[dict]:
    """A file's string uses."""
    return file_of(facts(files), path).get("strings", [])


def argument_uses(files: dict[str, str], path: str, call: str) -> list[tuple]:
    """The string uses of the calls of a name, each as its value, position, receiver chain's call names and
    bound symbol, whether it is a decorator's, and its line."""
    found = []

    for use in strings(files, path):
        site = use["site"].get("argument")

        if site is None or site["call"]["name"] != call:
            continue

        chain = []
        receiver = site.get("receiver")
        bound = receiver.get("bound") if receiver else None

        while receiver is not None:
            chain.append(receiver["call"]["name"])
            receiver = receiver.get("outer")

        found.append((use["value"], site["position"], chain, bound, site.get("decorator", False), use["line"]))

    return found


class ValueTests(unittest.TestCase):
    def test_works_out_constants_and_templates_through_names_bound_once(self):
        files = {
            "app/settings.py": "API = '/api'\nclass Config:\n    BASE = API + '/v1'\n",
            "app/calls.py": (
                "from app.settings import API, Config\n"
                "VERSION = 'v2'\n"
                "def run(user, n):\n"
                "    local = f'{API}/users'\n"
                "    send(API)\n"
                "    send(Config.BASE)\n"
                "    send(local)\n"
                "    send(f'{API}/{VERSION}/users/{user}')\n"
                "    send('/a/' + user + '/b')\n"
                "    send('/a/%s/%(k)s/%%' % user)\n"
                "    send('/a/{}/{name}/{{x}}'.format(user, name=n))\n"
                "    send(user, 3, None, key=3)\n"
            ),
        }

        self.assertEqual(
            [(value, position) for value, position, *_ in argument_uses(files, "app/calls.py", "send")],
            [
                ("/api", 0),
                ("/api/v1", 0),
                ("/api/users", 0),
                (["/api/v2/users/", None], 0),
                (["/a/", None, "/b"], 0),
                (["/a/", None, "/", None, "/%"], 0),
                (["/a/", None, "/", None, "/{x}"], 0),
                # A positional argument that is no string is left out; one given by name never is.
                (None, 0),
                (None, "key"),
            ],
        )

    def test_a_name_bound_more_than_once_or_assigned_through_its_class_has_no_value(self):
        files = {
            "app/calls.py": (
                "PATH = '/a'\n"
                "PATH = '/b'\n"
                "class Config:\n"
                "    BASE = '/c'\n"
                "Config.BASE = '/d'\n"
                "send(PATH)\n"
                "send(Config.BASE)\n"
            )
        }

        self.assertEqual(
            [value for value, *_ in argument_uses(files, "app/calls.py", "send")],
            [None, None],
        )

    def test_a_name_assigned_through_its_class_inside_a_tuple_for_or_with_target_has_no_value(self):
        files = {
            "app/calls.py": (
                "class Config:\n"
                "    BASE = '/c'\n"
                "    ROOT = '/r'\n"
                "    HOME = '/h'\n"
                "Config.BASE, other = '/d', 'x'\n"
                "for Config.ROOT in []: pass\n"
                "with g() as (Config.HOME, y): pass\n"
                "send(Config.BASE)\n"
                "send(Config.ROOT)\n"
                "send(Config.HOME)\n"
            )
        }

        self.assertEqual(
            [value for value, *_ in argument_uses(files, "app/calls.py", "send")],
            [None, None, None],
        )

    def test_a_list_of_strings_is_a_use_for_each_element_with_the_arguments_name(self):
        files = {"app.py": "send(methods=['GET', 'POST'])\nsend(methods=['GET', make()])\n"}

        self.assertEqual(
            [(value, position) for value, position, *_ in argument_uses(files, "app.py", "send")],
            [("GET", "methods"), ("POST", "methods"), (None, "methods")],
        )

    def test_a_string_a_name_bound_once_is_given_is_a_declared_value(self):
        files = {"app.py": "BASE = '/api'\nclass Config:\n    ROOT = f'{BASE}/v1'\nAGAIN = 'x'\nAGAIN = 'y'\n"}

        self.assertEqual(
            strings(files, "app.py"),
            [
                {"value": "/api", "site": {"declared": "BASE"}, "line": 1},
                {"within": "app.Config", "value": "/api/v1", "site": {"declared": "ROOT"}, "line": 3},
            ],
        )


class CallTests(unittest.TestCase):
    def test_a_calls_name_is_its_callee_as_written_with_an_imported_name_as_it_imports(self):
        files = {
            "requirements.txt": "requests\n",
            "app/calls.py": (
                "import requests as rq\n"
                "from requests import Session\n"
                "from app.tools import send\n"
                "rq.get('/a')\n"
                "Session('/b')\n"
                "send('/c')\n"
                "rq.Session().get('/d')\n"
            ),
            "app/tools.py": "def send(path):\n    pass\n",
        }
        found = [use["site"]["argument"]["call"] for use in strings(files, "app/calls.py")]

        self.assertEqual(
            found,
            [
                {"name": "requests.get"},
                {"name": "requests.Session"},
                {"name": "app.tools.send", "full": "app.tools.send"},
                {"name": "get"},
            ],
        )

    def test_every_argument_of_a_call_written_over_several_lines_carries_the_calls_line(self):
        files = {"app.py": "send(\n    '/a',\n    key='b',\n)\n"}

        self.assertEqual(
            [(value, line) for value, *_, line in argument_uses(files, "app.py", "send")],
            [("/a", 1), ("b", 1)],
        )

    def test_a_client_bound_once_by_assignment_or_with_is_the_receiver_of_its_calls(self):
        files = {
            "app/client.py": (
                "import requests\n"
                "import httpx\n"
                "def run(base):\n"
                "    session = requests.Session()\n"
                "    session.get(f'{base}/api/items')\n"
                "    with httpx.Client(base_url=base) as client:\n"
                "        client.post('/api/items', json={})\n"
                "    requests.request('DELETE', '/api/items/1')\n"
            )
        }

        self.assertEqual(
            argument_uses(files, "app/client.py", "get")
            + argument_uses(files, "app/client.py", "post")
            + argument_uses(files, "app/client.py", "requests.request"),
            [
                ([None, "/api/items"], 0, ["requests.Session"], None, False, 5),
                ("/api/items", 0, ["httpx.Client"], None, False, 7),
                (None, "json", ["httpx.Client"], None, False, 7),
                ("DELETE", 0, [], None, False, 8),
                ("/api/items/1", 1, [], None, False, 8),
            ],
        )


    def test_a_receivers_call_is_named_from_the_file_it_is_in_whichever_file_reports_it(self):
        files = {
            "app/parts.py": (
                "def make_part(name):\n"
                "    return name\n"
                "part = make_part('items')\n"
                "@part.route('/a')\n"
                "def one():\n"
                "    pass\n"
            ),
            "app/main.py": "from app.parts import part\n@part.route('/b')\ndef two():\n    pass\n",
        }

        self.assertEqual(
            argument_uses(files, "app/parts.py", "route") + argument_uses(files, "app/main.py", "route"),
            [
                ("/a", 0, ["make_part"], "app.parts.part", True, 4),
                ("/b", 0, ["make_part"], "app.parts.part", True, 2),
            ],
        )


class GetattrTests(unittest.TestCase):
    def test_a_getattr_whose_name_is_not_a_constant_is_unresolved(self):
        files = {"app.py": "NAME = 'save'\ndef run(thing, name):\n    getattr(thing, name)\n    getattr(thing, NAME)\n"}
        found = [reference["to"] for reference in file_of(facts(files), "app.py")["references"]]

        self.assertEqual(
            found,
            [{"name": "getattr"}, {"name": "getattr", "package": "stdlib"}, {"name": "NAME", "full": "app.NAME"}],
        )


class RouteTests(unittest.TestCase):
    FLASK = {
        "app/items.py": (
            "from flask import Blueprint\n"
            "PREFIX = '/items'\n"
            "bp = Blueprint('items', __name__, url_prefix=PREFIX)\n"
            "child = Blueprint('child', __name__)\n"
            "@bp.route('/<int:id>', methods=['GET', 'POST'])\n"
            "def show(id):\n"
            "    return bp.name\n"
        ),
        "app/main.py": (
            "from flask import Flask\n"
            "from app.items import bp, child\n"
            "app = Flask(__name__)\n"
            "app.register_blueprint(bp, url_prefix='/v1')\n"
            "bp.register_blueprint(child)\n"
        ),
    }

    def test_a_decorator_is_a_call_on_its_receiver_bound_to_the_module_name_with_its_prefix(self):
        uses = strings(self.FLASK, "app/items.py")
        decorated = [use for use in uses if use["site"].get("argument", {}).get("call") == {"name": "route"}]
        receiver = {
            "call": {"name": "flask.Blueprint"},
            "strings": [{"position": 0, "value": "items"}, {"position": "url_prefix", "value": "/items"}],
            "bound": "app.items.bp",
        }

        self.assertEqual(
            decorated,
            [
                {
                    "within": "app.items.show",
                    "value": value,
                    "site": {
                        "argument": {
                            "call": {"name": "route"},
                            "receiver": receiver,
                            "position": position,
                            "decorator": True,
                        }
                    },
                    "line": 5,
                }
                for value, position in [("/<int:id>", 0), ("GET", "methods"), ("POST", "methods")]
            ],
        )

    def test_a_registration_names_the_receiver_registered_and_its_own_receiver_across_modules(self):
        references = file_of(facts(self.FLASK), "app/main.py")["references"]
        registered = [reference for reference in references if "call" in reference]

        self.assertEqual(
            registered,
            [
                {
                    "to": {"name": "bp", "full": "app.items.bp"},
                    "line": 4,
                    "call": {
                        "call": {"name": "register_blueprint"},
                        "position": 0,
                        "receiver": {"call": {"name": "flask.Flask"}, "strings": [], "bound": "app.main.app"},
                    },
                },
                {
                    "to": {"name": "child", "full": "app.items.child"},
                    "line": 5,
                    "call": {
                        "call": {"name": "register_blueprint"},
                        "position": 0,
                        "receiver": {
                            "call": {"name": "flask.Blueprint"},
                            "strings": [
                                {"position": 0, "value": "items"},
                                {"position": "url_prefix", "value": "/items"},
                            ],
                            "bound": "app.items.bp",
                        },
                    },
                },
            ],
        )

    def test_a_fastapi_router_and_its_inclusion(self):
        files = {
            "app/users.py": (
                "from fastapi import APIRouter\n"
                "router = APIRouter(prefix='/users')\n"
                "@router.get('/{user_id}')\n"
                "async def read(user_id: int):\n"
                "    pass\n"
            ),
            "app/main.py": (
                "from fastapi import FastAPI\n"
                "from app import users\n"
                "app = FastAPI()\n"
                "app.include_router(users.router, prefix='/api')\n"
            ),
        }

        self.assertEqual(
            argument_uses(files, "app/users.py", "get"),
            [("/{user_id}", 0, ["fastapi.APIRouter"], "app.users.router", True, 3)],
        )
        self.assertEqual(
            argument_uses(files, "app/main.py", "include_router"),
            [
                (None, 0, ["fastapi.FastAPI"], "app.main.app", False, 4),
                ("/api", "prefix", ["fastapi.FastAPI"], "app.main.app", False, 4),
            ],
        )


if __name__ == "__main__":
    unittest.main()
