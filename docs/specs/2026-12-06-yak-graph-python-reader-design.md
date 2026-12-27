# yak-graph: the Python reader and Flask and FastAPI routes

**Status:** draft.

**Work item:** `2026-11-30-yak-graph-python-rust-readers` (its title still names Rust; the owner moved
the Rust reader to its own item, `2026-12-06-yak-graph-rust-reader`). It answers no issue.

**Amends:** `docs/specs/2026-11-30-yak-graph-first-slice-design.md` (**the first slice** below): its
HO-2, HO-3, READ-4 and PROTO-3 (a reader entry may take files by name, HOX-1 to HOX-3), IMP-2 (how a
Python symbol is named, PYF-1), FACT-1 and FACT-2 (Python's
facts, and references with several candidates, PYF-1 to PYF-9), RULE-2 (prefixes through module-level
receivers and registration calls, and route methods from a list, RT-1 to RT-6), RULE-3 (a call's
method from an argument and same origin, CALL-2, CALL-3), LINK-2 (Flask's
placeholders, LNK-1), LINK-5 (a call with no host links to its own project first, LNK-2), IMP-4 (a place
reached through an ambiguous reference, LNK-3), and its AMD-2 and VERS-2 (the Python toolchain and
release, DOC-1, REL-1 to REL-3).

**Builds from:** the analyzer's design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md`
in the yakshaver repository. The first slice already set aside its non-goal against languages beyond
TypeScript and JavaScript; this item adds nothing it goes against.

The requirement IDs are this spec's own. A reference to another spec's ID names that spec; an ID with
no spec named, such as FACT-4 or LINK-5, is the first slice's when this spec does not define it.

How to read the marks: **owner** marks what the owner decided in this item's brainstorm, which is on
the work item's record (`yak work brainstorm-show --item 2026-11-30-yak-graph-python-rust-readers`).
Everything else not taken from the first slice is the **session's call**: the session that wrote this
spec decided it, and the owner has not ruled on it.

## Intent

yak-graph answers "what does changing this affect?" across a store's projects and languages. The first
slice built it for TypeScript, JavaScript, C# and SQL. The owner wants it to cover the languages they
use so that codegraph and graphify, the per-repository graph tools yakshaver's pack installs, can be
retired (owner). Python is one of them, and the next to do; the Rust reader is its own item (owner).

The Python the owner works with today is one work codebase (named only on the work item's record): about
ten projects, each its own git repository, about 250 Python files. One project has a `pyproject.toml`;
the rest list their dependencies in `requirements.txt` alone. Every one is a Flask or FastAPI web app
(about 420 route decorators in all), most with a JavaScript or TypeScript front end in the same
repository calling those routes. The projects rarely import each other: code is copied between them
rather than shared. The one link that crosses repositories today is HTTP: several projects check a
sign-in by calling another project's route, building the URL as an f-string whose server part comes
from run-time data and whose path is constant.

So the impact question, asked of that code, mostly stays inside one project, which is correct (owner).
But the layout today is not the layout tomorrow: if the projects start sharing code, the answer must
cross them as it does for C# and SQL (owner). And because routes are what cross repositories, a reader
that followed only imports and calls would answer "nothing else is affected" about a route that three
other repositories call (owner: route links must be supported).

What the tools being retired do with Python sets the floor (owner: look at them first). Both read
Python with tree-sitter. Given `svc = make_service(); svc.send()`, codegraph guesses one `send` by
name, scoring candidates by how a variable's name resembles a class name, and keeps only the best,
with a confidence number; graphify makes no link unless the receiver is `self`, `cls` or `super`.
codegraph matches `self.m()` by the bare name `m`, which can land on another class's method; graphify
resolves it only inside one file. Only codegraph reads type hints and `x = Foo()`, by a text pattern.
codegraph recognizes Flask and FastAPI route decorators; neither tool has anything for `requests` or
`httpx` calls, so neither can find the cross-repository link above. Neither ever says it was unsure
between several candidates.

The bar is the first slice's (owner): resolve what the code makes certain, list every candidate where
several match, mark what is decided at run time as unknown, and name what was not read. A missed caller
and a wrong caller listed are both failures (owner). The floor for a call the reader cannot pin down is
to link every candidate, marked ambiguous; being better than that floor is the desired outcome (owner).

Terms, beyond the first slice's:

- **A receiver** is the value a call is made on: `bp` in `bp.route("/x")`.
- **A route receiver** is a value routes are declared on: a Flask `Blueprint` or app, a FastAPI
  `APIRouter` or app. The analyzer knows none of these names; the rules give them (RT-1).
- **A registration call** attaches a route receiver to another, with a prefix: Flask's
  `register_blueprint`, FastAPI's `include_router` (RT-3).
- **Bound once:** a name that exactly one binding in its scope (a module, a class body or a function)
  gives, counting every branch: one `=` assignment to the plain name (an annotated one with a value
  included), one `def` or `class`, one import, one `with ... as`, or a function's parameter. A name that a second binding
  of any of these kinds gives, or that a `for` or comprehension target, `except ... as`,
  `:=`, an augmented assignment (`+=`), `del`, or a `global` or `nonlocal` statement touches anywhere in
  that scope, is not bound once; nor is a module-level name a function rebinds through `global`, or a
  class-level name assigned through the class anywhere (`Config.BASE = ...`).
- **A call with no host:** a call end whose path is a constant or a template with no scheme
  (`https:`), no `//` host and no hole before its first constant part, as `fetch("/api/items")` or
  `fetch("api/items")` (LNK-2). `"https://host/api"` and `f"{base}/api"` have a host.

## Goals, non-goals and anti-goals

**Goals:**

- Asking the impact of a Python file or symbol lists every place in the store that the change
  affects, through imports, calls, class inheritance, routes and packages, as the first slice does for
  the other languages (owner).
- Changing a Flask or FastAPI route reaches its callers: `fetch` calls in the project's own front end
  and `requests` or `httpx` calls in other Python projects, with the route's prefixes from its blueprint
  or router and from where that is registered (owner).
- A method call is resolved through `self` and `cls`, imports, assignments, type hints, return types
  and attributes set in `__init__`; a call still not pinned down links every candidate, marked
  ambiguous (owner for the floor; session's call for the ways beyond it).
- A project that publishes a Python package links to the projects that depend on it (owner: shared
  code later must link as it does for C#).
- The reader ships as its own npm package and is released as the C# and SQL readers are.

**Non-goals:**

- A duplication check for Python. The owner's note that the code is mostly copied explains why few
  links exist today; it is not a request (owner).
- The Rust reader (owner: its own item). A Go reader (owner: not in this group).
- A type checker (mypy, pyright) or a full type inference: the reader works a variable's class out only
  in the ways PYF-6 lists. Session's call: each is a local, deterministic reading of the project's own
  code, and a checker would mean third-party code, which the reader never reads (owner, the first
  slice).
- Django, Starlette's own routing, aiohttp, Flask-RESTful and other frameworks. The rules are pack
  data, so each can be added later without an analyzer release; this item writes Flask's and FastAPI's
  (session's call: they are what the code this is for uses).
- Jupyter notebooks, Cython, `.pyi` stub files. Session's call: none is in the code this is for.
- Routes registered by a call rather than a decorator (Flask's `add_url_rule`, FastAPI's
  `add_api_route`). A pack may name them in a rule's call source, but the route end then lands on the
  function holding the call, not on the view function passed to it. Session's call: the code this is
  for declares its routes with decorators.
- Following a value through a function's parameters (a blueprint passed to a helper that registers
  it), `sys.path` changes made at run time, or `importlib` (session's call; Risks).

**Anti-goals,** failures even if it technically works:

- One candidate chosen silently where several match: a method call linked to one `send` of several, as
  codegraph does, or a route call linked to one copy of a route of several (owner).
- A call dropped silently because the reader could not pin it down, as graphify does (owner).
- "Nothing else is affected" about a route that other repositories call (owner).
- A reader that runs the project's code, including through a virtual environment's `.pth` files or
  `PYTHONPATH`, writes inside a checkout (bytecode caches included), or uses the network (the first
  slice's READ-5).
- Committed text naming the owner's work codebase, its projects, paths or routes, or copying its code
  (CONTRIBUTING.md, "No private names").

## Requirements

### The Python reader

- **PYR-1** The Python reader is an external reader (READ-2): a Python program in `readers/python/`, with
  its own tests (TST-1), speaking the reader protocol (PROTO-1 to PROTO-6, protocol version 1, with the
  optional fields this spec adds). It parses with Python's own `ast` module and uses the standard library
  only, so installing it installs nothing else. Session's call: `ast` is the language's own parser, and a
  reader with no dependencies has nothing to install into an environment it must not touch.
- **PYR-2** It needs Python 3.11 or later (`tomllib`, which reads `pyproject.toml`, is in the standard
  library from 3.11; 3.10 reached its end of life in October 2026). A file the running Python cannot
  parse, such as one using syntax newer than it, is a file that does not parse (FACT-5), with Python's
  message and the Python version, and the rest is read. Session's call. Since what parses depends on
  the Python found, the runtime's version is among CMD-4's runtimes: the same Python version, to its patch release,
  gives the same answer, and a different one may not. The reader's output depends on nothing else:
  files in the order given, facts in source order, and every list of candidates or names sorted by
  UTF-8 bytes, never in a set's or a dictionary's own order.
- **PYR-3** It is started as `<python> -I -S -B -X utf8 <reader's main file>` (READ-6): `-I` ignores
  `PYTHONPATH` and the user's site folder, `-S` loads no `site` module, so no virtual environment's
  `.pth` file runs, `-B` writes no bytecode, and `-X utf8` makes text UTF-8. `-I` also leaves the main
  file's own folder off the import path, so a reader made of several modules puts that folder, and no
  other, on its import path itself before importing them. The reader still writes its
  messages to standard output as UTF-8 bytes with `\n` line ends, whatever the platform, and reads its
  input the same way (PROTO-2). The engine works out which Python to name (OWE-1). Session's call:
  each flag closes a way the project's environment could run code or change output.
- **PYR-4** A failure while reading one file, whatever its kind (a `SyntaxError`, a `RecursionError` on
  deeply nested code, a `MemoryError`, a `ValueError` from a null byte, an encoding error), is caught and
  reported as that file not parsing (FACT-5), and the reader goes on to the next file. Only a failure
  outside any file's reading ends a `read` with `failed` (PROTO-4). Session's call: one file must never
  skip every Python project after it (SKIP-3).
- **PYR-5** It decodes a source file as Python does: the encoding its first two lines declare, else
  UTF-8, with a byte-order mark honored.
- **PYR-6** Its reader entry (HO-2) names the extension `.py` and the file names of HOX-1, the runtime
  "Python 3.11 or later", and the kinds of declaration its files supply: `route`, `call` and `package`
  (LINK-6). Session's call.

### Files given by name

- **HOX-1** A reader entry in the hand-off file may name **file names** besides extensions: each an
  exact name, or a name with one `*` standing for any characters and no other wildcard, matched
  against a file's last path part without regard to letter case, as READ-4 compares extensions. A file whose name an entry names is given to that reader, even
  when another entry takes its extension. The Python reader's entry names `pyproject.toml` and
  `requirements*.txt`. Amends HO-2 and READ-4. Session's call: taking `.toml` and `.txt` by extension
  would give the reader every text file and collide with a Rust reader taking `Cargo.toml`; the
  built-in reader already takes `package.json` by name.
- **HOX-2** Two entries whose file names could match one name stop the run when the hand-off file is
  read, as two entries taking one extension do (HO-3), naming both. With one `*` at most, that is
  decided on the names alone, letter case ignored: two exact names that are equal; an exact name the other's pattern
  matches; or two patterns, `a*b` and `c*d`, where one of `a` and `c` starts the other and one of `b`
  and `d` ends the other. An entry naming a file name
  the built-in reader takes by name (`package.json`, the tsconfig files, the workspace list), or one
  that matches a file of an extension the built-in reader takes (`*.ts`), is refused in the same way.
  A file-name pattern may match files of an extension another external reader takes; the name wins
  (HOX-1). Amends HO-3.
- **HOX-2a** A reader's `hello` (PROTO-3) lists the file names it reads beside its extensions, and a
  reader that does not read every file name the hand-off file gives it is a failed reader, as for
  extensions. Amends PROTO-3.
- **HOX-3** The hand-off format 2 schema gains a reader entry's file names as an optional list, and the
  analyzer's `interface` output says it reads them. It only adds (VERS-1). An analyzer from before it
  ignores the field (HO-2), and refuses the Python reader's facts (PYF-1a's new kinds and ecosystem
  are not in its schema). So `interface` also says the analyzer reads Python's facts, and the engine
  writes the Python reader's entry, with a command, only for an analyzer whose `interface` says both;
  for an older one it writes the entry with the reason "the analyzer is too old to read Python" and the
  fix, the `yak` command that updates the analyzer (SKIP-2, OWE-1).

### Python's facts

- **PYF-1** The Python reader declares (FACT-1, FACT-2): each module, which is its file, known by its
  path from the project's root (an import reaches it through one of PYF-3's folders); each class, function and method, with nested classes inside
  their class; and each name at a module's or a class's top level that is bound once (Terms), as a
  constant or a variable; and each instance attribute of a class, as a member: a name its class body
  annotates with no value (a dataclass field), or an attribute any of its methods assigns through
  `self` (`self.client = ...`), declared once at its first such line. A function nested inside a
  function is part of it, not a symbol of its own.
  A `def` or `class` name given more than once in one scope (a property's getter and setter,
  `typing.overload`s, a `def` in each branch of an `if`) is one symbol, at its first line, as every
  overload of a C# method is one (IMP-2), with every body's references its own. Any other module- or
  class-level name bound more than once is declared once, at its first binding, with no constant value
  (FACT-4). A name an import gives in more than one place (`try: import x` / `except: import y as x`)
  is a reference with several candidates (PYF-7) wherever it is used, one for each import.
  An `IMP-2` symbol is written `Class.method` or `Outer.Inner.method`; a module-level function or name
  is written as it is named. Session's call: this is C#'s level of detail (types and their members)
  with Python's module-level functions and names added.
- **PYF-1a** In the protocol (PROTO-6), a module is a declaration of the new kind `module`, named by
  its path; a module-level function is of the new kind `function`, within its module; a class is a
  `type` and a method or a class-level name a `member`, within their class; a module-level name bound
  once is a `member` within its module. A module's **dotted name** is its path from the project's root
  with `/` as `.`, `.py` dropped, and a final `__init__` dropped (`app/models.py` is `app.models`,
  `app/__init__.py` is `app`); a module declaration is named by it, and every symbol declared at a
  module's top level has it as its namespace, so its full name is `app.models.User` and a class of the
  same name in another module is another symbol (the core keys types and members by full name). A
  member's `within` is its class's full name (`app.models.User`). IMP-2's `--symbol` still takes
  `User.save`, matched against the end of the full name as for C#. Package facts gain the ecosystem `python` (PKG-3), and the
  standard library is the external package `stdlib` in it (PYF-3). The schema gains these values; they
  only add (VERS-1). Session's call: C#'s kinds already fit a class and its members, and the two new
  kinds are what C# has no word for.
- **PYF-2** It reports references (FACT-1): each name, attribute, call and decorator use, from the
  symbol it is in to the symbol it resolves to (PYF-3 to PYF-7). A decorator's uses are in the
  decorated function or class. A call's arguments are reported as FACT-1 reports them: positional by
  position and keyword by name, with a call's receiver chain (FACT-1, PYF-5).
- **PYF-2a** A call's name is its callee as written, the names and attributes joined by dots, with a
  name an import gives written as the dotted name it imports (`import requests as rq` makes `rq.get`
  the call `requests.get`; `from requests import Session` makes `Session()` the call
  `requests.Session`):
  `requests.get(...)` is `requests.get`, `bp.route(...)` and `@bp.route(...)` are `bp.route`,
  `get(...)` is `get`. A callee that is an attribute of a call's result (`requests.Session().get(...)`)
  is named by the attribute alone, `get`, with that call as its receiver (FACT-1); so is a callee
  reached through a name bound once to a call (`s = requests.Session()`, then `s.get(...)`, PYF-5),
  whose chained name (RULE-19) is then `requests.Session.get`. A rule names a call as RULE-1, RULE-10
  and RULE-19 say: `get` matches the last name of any of these, and `requests.get` or
  `requests.Session.get` matches the call written or chained that way. Session's call: it is how the
  built-in reader writes a TypeScript call, so the matching needs no change.
- **PYF-3** An absolute import `a.b` resolves to `a/b.py` or `a/b/__init__.py` under these folders
  (a folder with neither file, a namespace package, holds modules but is no module itself: `import a`
  of one is a reference to no symbol and is not counted, and `from a import b` reaches `a/b.py`): the importing file's own folder, each
  folder above it up to the project's root, and the root's `src/`. Found under one, it is an exact
  reference; found under several, it is a reference with several candidates (PYF-7), one for each.
  When the first name is also in `sys.stdlib_module_names` (`email`, `logging`), the standard
  library's module is one more candidate: which one Python loads depends on the folder the script
  runs from, which the reader does not know.
  A relative import resolves from the importing file's package, as Python resolves it; one that
  leads to no file of the project is unresolved (FACT-3). An absolute import found in none of the
  folders is external (FACT-3), never counted as unresolved: named with the standard library when its
  first name is in the running Python's `sys.stdlib_module_names`; else with the package the project
  lists as a dependency (PKG-2) of that name, compared after PKG-3's normalizing; else with no package
  (`yaml`, whose package is `PyYAML`). PKG-4 can still land it in a project of the store. A name the
  running Python's `builtins` module holds (`print`, `len`, `dict`), used where no binding or import
  gives it, is external, named with the standard library, and not counted.
  Session's call: Python puts the folder of the script it runs on its import path, and the reader does
  not know which script or folder that is, so every folder that could be it is a candidate and none is
  chosen silently; an import name is never guessed into a package name.
- **PYF-4** A string constant's value is worked out (FACT-4) for a name bound once at a module's or a
  class's top level, or in a function, including one imported from another module of the project or
  read as a class attribute (`Config.BASE`). An f-string, a `+` concatenation, a `%` format and a
  `.format(...)` call on a constant are templates: their constant parts with a hole for each run-time
  part. Any other argument is a string use with no value. A list or tuple of string constants passed as
  an argument is reported as a string use for each element, with the argument's position or name.
  Session's call: these are the ways the code this is for builds paths; the list is what a route's
  `methods` argument is (RT-4).
- **PYF-5** A receiver chain (FACT-1) is followed through a name bound once in the same function, as
  today, and also through a name bound once at a module's top level, in the same file or imported from
  another module of the project: `bp = Blueprint(...)` in one file and `@bp.route("/x")` in it or in a
  file that imports `bp` report the decorator's receiver as the result of the `Blueprint` call, with its
  arguments, and also the symbol the receiver is bound to (the module-level name `bp`, as PYF-1 declares
  it). A registration call's argument that names a receiver is a reference to that same symbol, so
  RT-3 joins a registration to its routes by the symbol, never by two group calls that look alike. The
  protocol's receiver gains the bound symbol as an optional field (VERS-1). A name bound once by
  `with X(...) as c` or `async with X(...) as c` is bound to the call `X(...)` for this chain, as an
  `=` assignment is. Amends FACT-1 for Python; the built-in reader is unchanged (session's call: route receivers
  live at a module's top in Python, and the first slice's TEST-9 keeps a TypeScript module-top binding
  unmatched on purpose).
- **PYF-6** The reader resolves `x.m()` (and `x.attr`) to the member `m` of a class when it can work out
  `x`'s class in one of these ways, the first that applies:
  - `x` is `self` or `cls` in a method of that class: the class, then its base classes in Python's
    method order, searched for `m`;
  - `x` is a name bound once to `Foo(...)`, where `Foo` resolves to a class of the project;
  - `x` has a type hint (`x: Foo`, a parameter `x: Foo`, or `Optional[Foo]`, `Foo | None`, written
    plain or quoted as `"Foo"`, which is read as the expression inside it) naming a class of the
    project;
  - `x` is bound once to a call of a function or method whose return hint names a class of the
    project, or whose every `return` is `Foo(...)` of one class;
  - `x` is `self.attr`, and the class's `__init__` binds `self.attr` once, to `Foo(...)` or with a hint
    naming `Foo`.

  `super().m()` resolves to the first base class that has `m`. When the class is known but neither it
  nor any base class of the project has `m`: the reference is external with no package (FACT-3) when a
  base class in its method order is from outside the project, since `m` can come from there; else it
  is unresolved and counted (IMP-5), since `m` should have been the project's (a `__getattr__`, or a
  member set at run time). Owner for `self`, `cls`, assignments and
  hints (the floor); session's call for return types and `__init__` attributes (beyond it).
- **PYF-7** A method call whose receiver is known not to be the project's own is external or
  unresolved (FACT-3), never a candidate of the project's methods: a receiver that is a literal (a
  string, number, list, dict, set or tuple), the result of a built-in function, a name imported from
  outside the project or an attribute or call result reached from one (`request.args.get`,
  `requests.Session().get`), or a name whose hint names a class from outside the project. A method call
  whose receiver's origin PYF-6 cannot work out and this does not rule out (a parameter with no hint,
  the result of a call that resolves to no class) is a reference with **several
  candidates**: the method `m` of every class of the project that has one, its own or inherited from
  a base class of the project (an inherited one is the base's method, named once). When the same
  function calls other methods on the same name bound once, a class whose method order is all the
  project's and that lacks one of them stops being a candidate; a class with a base from outside the
  project stays, since it may inherit the method from there. The reference is always marked
  ambiguous, with every candidate named, even when one is left: a guess is never shown as certain,
  only PYF-6's ways make an exact reference; none is external with no package (FACT-3),
  not counted as unresolved, since no method of the project can be the one called. IMP-5's count of
  unresolved names stays for names that should have been the project's: a relative import leading
  nowhere, a member PYF-6 finds on no class of a known class's method order when every base is the
  project's, a name used in a module that no binding or import in it gives, and a `getattr` whose name
  is not a constant (a member chosen at run time, which could be any of the project's). Owner: never one
  candidate chosen silently, and never the call dropped. The protocol gains several candidates as an
  optional field of a reference (VERS-1).
- **PYF-8** Type relations (FACT-1): a class extends each base class that resolves; a method overrides
  its base classes' method of the same name. IMP-1's implementation links follow them, so a change to a
  base method reaches the subclasses' overrides, and a call to an override's base reaches it.
- **PYF-9** A decorator is reported as a call (`@bp.route("/x", methods=["POST"])` as the call `route`
  with receiver `bp`, or `@app.get("/x")` as `get`), its string uses in the decorated function, so the
  route end lands on the function. Session's call: a decorator with a receiver is a call on that
  receiver, which RULE-2's call source and receiver chain already read; an attribute in C# has none.

### Packages

- **PKG-1** A project publishes a package (FACT-6) when its root's `pyproject.toml` has a `[project]`
  table with a `name`, and a `[build-system]`: the name and the `version`, or, for a version marked
  dynamic, the text `dynamic`, which LINK-4 shows as the publishing project's version.
  Its **top-level modules** are the packages and modules directly under the folder setuptools'
  `[tool.setuptools.packages.find]` table's `where` list names, when the file has one; else under `src/` when it holds a package;
  else under the root. `src/` holds a package when it holds a folder with an `__init__.py` or a `.py`
  file directly. The publishing fact (FACT-6) lists these top-level module names, and the analyzer's
  core, not the reader, matches an import to them (PKG-4), as it lands a TypeScript import (LINK-4).
  Other build backends' settings are not read, and an import PKG-4 cannot land
  on a module stays on the package as a whole (LINK-4). Session's call: a web app with a
  `pyproject.toml` that has no build system is not a package; one that has one can be installed, so it
  publishes.
- **PKG-2** A project depends on (FACT-6) each package its root's `pyproject.toml` lists in
  `[project].dependencies` and `optional-dependencies`, and each its `requirements*.txt` files list,
  anywhere in the project, with the version range given. In a requirements file: a `-r` or
  `--requirement` include is followed inside the project and not outside it; a `-e` or path or URL
  requirement depends on the name it gives (`name @ file:../shared`, `#egg=name`) and on nothing when it
  gives none, which the project's facts note once; `-c` constraints, options, markers and hashes are
  read past; extras are dropped from the name. A line the reader cannot read is noted once and
  skipped. Session's call.
- **PKG-2a** A `pyproject.toml` with no `[project]` table (as Poetry before version 2 writes it, under
  `[tool.poetry]`) gives no package facts, and the project's facts note once that its package and
  dependencies were not read, with the build backend the file names; every answer that reads the
  project shows the note (IMP-5). Session's call: the code this is for uses `[project]` or none.
- **PKG-2b** The reader never opens a file whose real path, through any link, is outside the project's
  root; such a file, or a `-r` include that leads to one, is noted and skipped (READ-5).
- **PKG-3** Package names are compared as PEP 503 normalizes them: lower case, with each run of `-`,
  `_` and `.` as one `-`. LINK-4 links a Python dependency to the project that publishes that
  normalized name, in the ecosystem `python`.
- **PKG-4** A depending project's import that PYF-3 finds in none of its folders, and whose first name is a top-level
  module of a package it depends on lands on that module, and the symbol it names in it, in the
  publishing project (LINK-4's landing). A member reached through such an import (`Foo().m()` or
  `x.m()` with `x: Foo`, `Foo` imported from the package) is reported by the reader as an external
  reference with its full dotted name as imported (`shared.models.Foo.m`), given in two parts, the
  module the import names (`shared.models`) and the path within it (`Foo.m`), and the core lands it on that
  member in the publishing project, else on the class, else on the module, as LINK-4 lands a C#
  reference to an external symbol. Session's call: the publishing project's own source says which
  modules it provides, so no import name is guessed.

### Route and call rules

- **RT-1** HTTP route rules (RULE-2) read Python routes through their call source: a call name, its
  method, and the argument that is the route's template (`route` at position 0 or named `rule`, `get`
  with GET, and so on). The group call source gives a route receiver's own prefix from a named argument
  (`Blueprint`'s `url_prefix`, `APIRouter`'s `prefix`), through PYF-5's receiver chain. Session's call:
  RULE-2 already reads both; only the receiver chain is new.
- **RT-2** A rule's call name matches a decorator call as any call (PYF-9, RULE-19). An HTTP route
  rule may set **decorators only**: then only a decorator call makes its route ends, never a call in a
  function's body (`config.get("x")`). The generic pack's Python route rules set it and name their
  calls by chained name through the route receiver's group call, as PYF-2a writes it
  (`flask.Blueprint.route`, `flask.Flask.route`, `fastapi.APIRouter.get`, `fastapi.FastAPI.get`,
  RULE-19), never a bare `get` (OWE-2). The schema gains it as an optional field (RT-6).
- **RT-3** An HTTP route rule may name **registrations**: calls, each with a name, the argument that is
  the route receiver registered, the argument that is the prefix, and whether that prefix **replaces**
  the registered receiver's own (Flask's `register_blueprint`) or **goes before** it (FastAPI's
  `include_router`). A registration call whose receiver argument resolves to a route receiver (a name
  bound once to a group call, PYF-5) gives that receiver's routes the prefix, outermost first: the
  registering receiver's own prefixes, then the registration's, then the receiver's own unless
  replaced. The registering receiver's own prefixes include those its own registrations give it, so
  prefixes nest: a blueprint registered on a blueprint that is registered on the app takes all three
  levels, outermost first. A cycle of registrations is followed once round and no further. A receiver registered twice gives each of its routes one route end for each registration.
  A registration through anything else (a receiver passed as a parameter, taken from a list or a loop,
  or registered by a helper function) is not followed. Amends RULE-2. Session's call: one rule kind
  gains one prefix source; a project's own helper is covered only when a pack names the helper itself
  as a registration (RT-5).
- **RT-4** An HTTP route rule may name a **methods argument**: a named argument whose string uses
  (PYF-4) are the route's methods, one route end for each, with a default when the argument is absent
  (Flask's `methods`, default GET). A methods argument with no value makes a route end of method any.
  Amends RULE-2.
- **RT-5** A registration rule's call name may be any call, so an organization's pack can name its own
  helper that registers a receiver, when the helper takes the receiver and the prefix as arguments. The
  analyzer names no helper (RULE-1).
- **RT-6** The hand-off format 2 schema gains RT-3's registrations and RT-4's methods argument as
  optional fields of an HTTP route rule. They only add (VERS-1); an analyzer from before refuses a rule
  with them, as RULE-15 says of a field a rule's kind does not have.
- **CALL-1** HTTP call rules (RULE-3) read Python calls by their call source: `requests.get` with GET,
  `requests.request` with its method from argument 0, and so on, and the same for `httpx` and a
  `Session`, `Client` or `AsyncClient` bound once from them, by `=` or `with ... as` (PYF-5). A client given a `base_url` is not read for it: its calls'
  paths are what is written at the call. Session's call: the path is what LINK-2 matches, and a base
  URL is a server.
- **CALL-2** An HTTP call rule may name a **method argument**: the argument whose string use gives the
  call's method (`requests.request`'s argument 0); a use with no value makes a call end of method any.
  The hand-off format 2 schema gains it as an optional field of an HTTP call rule, which only adds
  (VERS-1); an analyzer from before refuses it, as RULE-15 says. Amends RULE-3.
- **CALL-3** An HTTP call rule may set **same origin**: its calls with no host go to the server the
  page came from (a browser's `fetch`, a client given no base URL). Only those calls take LNK-2's own
  project first; a rule without it, as for `requests`, `httpx` and C#'s `HttpClient`, whose base address
  may be set where the reader cannot see it, keeps today's matching. The generic pack sets it on the
  browser's `fetch` (OWE-2). The schema gains it as an optional field (RT-6). Owner, on the session's
  proposal from the spec's critic review, open to change later: a client with a base URL set elsewhere would otherwise link a call to another
  repository's route to the caller's own copy, marked exact.

### Links

- **LNK-1** LINK-2's placeholder styles gain Flask's: `<id>` and `<int:id>`, each one parameter.
  Flask's `<path:p>` and FastAPI's `{p:path}`, which span segments, make a route end match a call whose
  path has one or more segments from there on. Amends LINK-2.
- **LNK-2** A call with no host, made by a rule that sets same origin (CALL-3), whose own project
  declares a route it matches links to that
  project's matching routes alone, judged as LINK-5 judges matches inside one project (exact, or
  ambiguous when the project declares the same method and path twice); it is not matched across
  projects. A call with no host whose project declares no
  matching route, and every call with a host or a hole before its first constant `/` (a base URL known
  at run time), and every call of a rule without same origin, are matched across projects as LINK-5
  says. This holds for every language's call ends.
  Amends LINK-5. Owner: copied code declares the same route in many projects, and a call with no host
  goes to the server the page came from; the owner accepted that a development server that forwards
  such a call to another project would be linked wrongly when the caller's project declares the same
  route.
- **LNK-3** A place reached only through a reference with several candidates (PYF-7) is marked
  ambiguous, as one reached through an ambiguous link is (IMP-4), and the answer names the other
  candidates. Amends IMP-4.

### Proof

- **TST-1** The reader's own tests are Python's `unittest`, standard library only, in
  `readers/python/tests/`: they read made-up Python projects and check the facts against expected facts
  written in the test (the Rust tests, which already validate JSON Schemas, check the reader's output
  against the protocol's schema, PROTO-6), check that reading a project changes
  no file in it and writes no `__pycache__`, and cover each requirement of PYR, PYF and PKG with a
  negative case beside it.
- **TST-2** Made-up projects (CONTRIBUTING.md's rules), each its own git repository, written to the shape
  the Intent describes without copying it: a Flask API whose blueprint takes its prefix at registration,
  a second Flask app with its own front end that calls its own routes and checks a sign-in by calling
  the first API with an f-string whose server comes from run-time data, a third app that copies the
  sign-in check and declares a route the second also declares, and a FastAPI project with a router
  prefix and an `include_router` prefix. The impact of the first API's sign-in route reaches the callers
  in both other apps, each step named; the second app's front end's call to its copied route links to
  its own app alone (LNK-2); and a third project depending on a package the FastAPI project publishes
  reaches it through the package link.
- **TST-3** The same projects show, each with its expected answer written in the test: a method call
  resolved by each way PYF-6 lists; a call with two candidate classes, ambiguous with both named, and
  narrowed to one by a second method call; a blueprint registered twice; a blueprint registered by a
  helper no rule names, its callers listed as ends that matched nothing (IMP-4); a route's `methods`
  list; `<int:id>` and `<path:p>`; a file that does not parse and one that raises `RecursionError`, each
  named, with the rest read; a requirements file with an include, an editable requirement and a
  normalized name; a method call on a literal, a built-in's result and an external import's attribute,
  each external and not a candidate (PYF-7); a module found under two of PYF-3's folders, ambiguous; and
  the Python reader not installed, its projects skipped in part (SKIP-1). LNK-2 also has a test of its
  own with facts written in the test (as the first slice's TEST-3): a TypeScript front end and a C# API
  in one project, a second C# API elsewhere declaring the same route, the front end's call with no host
  linked to its own project alone, and a call built on a base URL still ambiguous across both.
- **TST-4** The tests that start the Python reader need Python 3.11 or later; CI provides it on all five
  targets: through `actions/setup-python` on Windows and macOS, and in the manylinux containers the
  Linux targets build in, through the interpreter the image ships (`/opt/python/cp311-cp311/bin/python`),
  named by `YAK_TEST_PYTHON`. The Rust tests take the Python named by the environment variable `YAK_TEST_PYTHON`, else
  the first of `python3` and `python` on `PATH` whose `--version` is 3.11 or later, never the `py`
  launcher; one that finds none fails with one line naming Python 3.11 or later and the variable,
  never skips (as the first slice's AMD-2 says of the .NET readers). They start the reader from its
  source folder as PYR-3 says; it has no build step.
- **TST-5** The check on the owner's work codebase: a hand-off file written by hand for its Python
  projects, kept outside every repository, and the impact asked of the sign-in route the Intent
  describes. It reaches the callers in the other repositories. The answer and the hand-off file's shape
  are recorded on the work item's record, never committed (owner: the impact question about that code).

### Release and documents

- **REL-1** `readers/python` is a release component of its own, released as the first slice's VERS-2
  and CONTRIBUTING.md's "The readers' releases" say: release-please versions it, and the npm package
  `@dabay6/yak-reader-python` under `npm/readers/python/` holds the reader's Python files, started as
  PYR-3 says. Session's call: yakshaver's tool installs know npm already, and the reader's files are the
  same on every platform.
- **REL-2** Its first release is the first publish of a new package: with an access token, then
  trusted publishing set up for it, before npm stops publishing with tokens, around January 2027
  (GitHub's changelog of 2026-07-08, noted on the work item). Trusted publishing, and the staged
  publishing it offers, can be set up only on a package that already exists (the skeleton spec's
  notes on npm's rules), so if the first release comes after that, the owner publishes it by hand. The release workflow's check installs the published package on each
  target, starts it with Python and reads its `hello` back, as it does for the .NET readers.
- **REL-3** A change to the protocol's schema or the hand-off schema that touches the C# and SQL
  readers' folders releases them too (CONTRIBUTING.md); this item does not plan one for its own sake.
- **DOC-1** CONTRIBUTING.md's "Toolchain" gains Python 3.11 or later, for the Python reader; "The gates"
  gain its test command (`python -m unittest discover -s readers/python/tests -t readers/python`,
  which puts the reader's folder on the tests' import path), before `cargo test`; and
  `readers/` is described with its `python/` folder. `README.md` names Python among the languages read
  through a reader program.
- **OWE-1** These go to yakshaver, through a work item this item opens there: the engine finding a
  Python 3.11 or later on each platform, by running it and reading its version, never the `py`
  launcher (which starts a second program, READ-6) and never the Microsoft Store's `python` stub; writing
  PYR-3's command with it; writing HOX-1's file names for an analyzer that reads them; and, when no
  suitable Python is found, writing the reason and the fix (SKIP-2: install Python 3.11 or later).
- **OWE-2** These go to yakshaver's content pack, through a work item this item opens there: the Python reader as a
  pinned tool with its runtime, extension, file names and the kinds it supplies (PYR-6); and the generic
  pack's rules for Flask (the route decorators, `Blueprint`'s `url_prefix`, `register_blueprint`, the
  `methods` argument), FastAPI (the method decorators and `api_route`, `APIRouter`'s `prefix`,
  `include_router`), each a decorators-only rule named through its group call (RT-2), and HTTP calls
  through `requests` and `httpx`, and same origin set on `fetch` (CALL-3).

  The item closes once each is filed there and TST-2 and TST-5 pass with `yak-analyzer impact`.

## Alternatives considered

- **Do what codegraph does: pick the best-scoring candidate for an untyped call.** Rejected by the
  owner: a wrong link hides the right one, and nothing says it was a guess.
- **Do what graphify does: no link for a call whose receiver is not `self`, `cls` or `super`.**
  Rejected by the owner: a caller dropped silently is a missed caller.
- **Only imports and calls, no route rules.** Rejected by the owner: in the code this is for, routes
  are what cross repositories, so the answer would say nothing else is affected when three
  repositories are.
- **A type checker (pyright, mypy) or Jedi as the reader's engine.** Rejected, session's call: each
  needs third-party code installed and reads the project's installed packages, which the reader never
  does, and none records string constants with where they are used, which the route links are made of.
- **tree-sitter, as both tools being retired use.** Rejected, session's call: `ast` is Python's own
  parser, always in step with the language, and needs nothing installed.
- **Python 3.10 with a TOML parser of the reader's own.** Rejected, session's call: 3.10 is past its
  end of life, and a hand-written parser is code to keep for one file.
- **Taking `.toml` and `.txt` by extension.** Rejected, session's call: every text file would go to the
  Python reader, and a Rust reader taking `Cargo.toml` would stop the run (HO-3).
- **Keep every copy of a route ambiguous across projects (LINK-5 as it was).** Rejected by the owner,
  on the session's proposal: with about ten copies of a route, nearly every front-end call would list
  every project.
- **Follow a blueprint through a helper function's parameters.** Rejected, session's call: it needs
  data flow through calls, which no reader does (the first slice keeps a route mapped on a value passed
  between methods unmatched); a pack can name a helper that takes the receiver and prefix as arguments
  (RT-5), and what is left shows as ends that matched nothing (IMP-4).
- **Resolve imports through `sys.path` changes the code makes.** Rejected, session's call: their values
  are worked out at run time; PYF-3's folders cover a script run from its own folder.

## Risks

- **A call guessed at many candidates floods the answer.** A common method name (`get`, `run`) on a
  receiver of unknown class names every class's method. Handled by PYF-6's ways of working the class
  out and PYF-7's narrowing; what is left is marked ambiguous, never presented as certain, and the
  answer's cut (IMP-6) bounds its size. Accepted: the owner prefers a candidate to check over a caller
  missed.
- **A dynamic call is missed.** `getattr(obj, name)()`, a function taken from a dictionary, or a
  callback passed around is not followed. A `getattr` with a run-time name is counted as unresolved
  (PYF-7, IMP-5), and the answer never says nothing else is affected while any count is above zero; a
  function taken from a dictionary or passed as a callback is a reference where it is named, so the
  place naming it is reached, but the place calling it is not. Accepted: following values through
  calls is a non-goal.
- **A route receiver is not followed.** An app or blueprint returned by a factory function
  (`app = create_app()`) and decorated outside it is a receiver the reader cannot trace to its group
  call (PYF-5 does not follow a value through a function's return), so its decorators make no route
  ends. Their callers show as ends that matched nothing, listed as may be affected (IMP-4). Routes on
  blueprints, which the code this is for uses, are followed.
- **A route prefix is missed.** A blueprint registered through a helper, a loop or a factory function
  takes only the prefixes the reader can see, so its routes may not match their callers. Their callers
  then show as ends that matched nothing, listed as may be affected (IMP-4), and `links` lists every
  one (CMD-2). TST-3 has a case.
- **A relative call is forwarded elsewhere.** A development server that forwards `/api` calls to
  another project, while the caller's project declares the same route, links the call to the wrong
  project (LNK-2). Accepted by the owner.
- **A different Python gives a different answer.** Syntax newer than the Python found does not parse
  (PYR-2), and the file is named in every answer. The runtime version is part of CMD-4's sameness.
- **The project's environment runs code in the reader.** A virtual environment's `.pth` files and
  `PYTHONPATH` could run project code at start. Handled by PYR-3's flags; TST-1 checks no file is
  written.
- **Windows output.** Python on Windows writes `\r\n` and a code page in text mode. Handled by PYR-3:
  the reader writes UTF-8 bytes with `\n`.
- **The wrong `python`.** The Microsoft Store stub, a Python 2 or an older 3 first on `PATH`. Handled by
  the engine checking the version before naming it (OWE-1); a wrong one that slips through fails its
  `hello` (SKIP-3), whose fix names Python 3.11 or later.
- **Import resolution finds the module in the wrong place, or not at all.** Two folders holding a
  module of the same dotted name make the import ambiguous, both named (PYF-3), never one chosen. A
  project that runs its scripts from a folder outside PYF-3's list resolves differently, which shows
  as unresolved references, counted (IMP-5).
- **Package names differ from import names.** Handled by PKG-4: only a published project's own source
  says what it provides; an import never guessed into a package stays external with no package named.
- **The new npm package cannot be published.** Handled as the first slice handled the .NET readers'
  first publish (REL-2); a new package answers 404 for a while after its first publish, which the
  separate item `2026-12-06-check-published-new-package-404` covers.

## Left to the builder

- The reader's module layout inside `readers/python/`, its main file's name, and the npm package's
  layout under `npm/readers/python/`.
- The names of the new fields in the protocol and hand-off schemas (file names, several candidates,
  a receiver's bound symbol, a package's top-level modules, registrations, the route and call methods
  arguments), within HOX-3, PYF-5, PYF-7, PKG-1, RT-6 and CALL-2, and how `interface` shows that the
  analyzer reads a reader entry's file names (HOX-3).
- Whether PYF-7's several candidates reuse the candidate list an unresolved reference already carries
  (`Target`'s `namespaces` in `src/facts.rs`) or a field of their own, as long as the protocol says
  which candidates are symbols of the project.
- The exact rule data OWE-2 hands to the pack, written as the made-up projects in TST-2 prove it.
- Whether `.format` and `%` templates (PYF-4) cover keyword holes and `%(name)s` forms, or only
  positional ones, once the tests show which appear.
