# yak-reader-python

yak-analyzer's reader of Python: it reads `.py` files, `pyproject.toml` and `requirements*.txt` files,
from their source alone, and hands yak-analyzer what they declare and use: the modules, classes and
functions they declare, what each name and call resolves to, the routes their decorators declare, the
calls they make, and the packages they publish and depend on. It never runs the project's code, writes
inside the project or uses the network.

yak-analyzer starts it as a program of its own, which speaks the reader protocol on its standard
input and output. The package holds the reader's Python files, which use the standard library alone
and run on Python 3.11 or later, on any platform:

```sh
python -I -S -B -X utf8 node_modules/@dabay6/yak-reader-python/reader/main.py
```

Each flag keeps the project's environment out of the reader: `-I` ignores `PYTHONPATH` and the user's
site folder, `-S` loads no `site` module, so no virtual environment's `.pth` file runs, `-B` writes
no bytecode, and `-X utf8` makes text UTF-8. A store's hand-off file names that command in the
reader's entry; yakshaver writes it.

The reader is released on its own, apart from yak-analyzer, from
[`readers/python`](https://github.com/dabay6/yak-analyzer/tree/main/readers/python) in the
yak-analyzer repository. A change to its npm package that changes what it does is noted here, so
that it is released.
