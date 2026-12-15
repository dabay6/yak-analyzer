# Changelog

## 0.1.0 (2026-12-11)


### Features

* **python:** add the python reader's session and file reading ([c2dabb1](https://github.com/dabay6/yak-analyzer/commit/c2dabb17460f3b65d1ba28d0a7e22f3dd896fb22))
* **python:** declare the symbols python files hold ([a45c4b2](https://github.com/dabay6/yak-analyzer/commit/a45c4b27495fae9c556b169b8c8cca837956295c))
* **python:** read the packages a python project publishes and needs ([e74c96d](https://github.com/dabay6/yak-analyzer/commit/e74c96dfe62bf64deeead3ee854c7407267ca745))
* **python:** release the python reader as an npm package of its own ([0a802cd](https://github.com/dabay6/yak-analyzer/commit/0a802cde9eeaec5b7c8d69907c82cd60f28454e9))
* **python:** report python calls, their strings and receivers ([d12844d](https://github.com/dabay6/yak-analyzer/commit/d12844daeb97ea399c2f382d272c7c69d8e8fd61))
* **python:** resolve method calls through what a receiver's class is ([40ee157](https://github.com/dabay6/yak-analyzer/commit/40ee157628c6fa1d3231febb35bf82a2bf6359f2))
* **python:** resolve names and imports in python files ([338e1af](https://github.com/dabay6/yak-analyzer/commit/338e1af290e8977dda703111c9c265d5168be2a2))
* the yak-graph Python reader (plan 2 of 3) ([b847b39](https://github.com/dabay6/yak-analyzer/commit/b847b39e93a0620330055f706fdd694bf91c5bc0))
* the yak-graph Python reader's proof, CI, release and docs (plan 3 of 3) ([7c2a250](https://github.com/dabay6/yak-analyzer/commit/7c2a250c138167ca84b28db473d908efd294c87c))


### Bug Fixes

* **python-reader:** keep an outside star import's built-in name as a member ([4334e41](https://github.com/dabay6/yak-analyzer/commit/4334e4146a74a3abe64931bd691f78277f29481d))
* **python:** bind type parameters and type aliases ([3f56579](https://github.com/dabay6/yak-analyzer/commit/3f5657900fc75bb7f5acb08c284647d1d358d606))
* **python:** declare attributes an augmented assignment gives self ([e2e2b48](https://github.com/dabay6/yak-analyzer/commit/e2e2b480996848c1e99cb310abd31a40817c9059))
* **python:** follow a base given type arguments, keep built-ins under an outside star import, and keep a twice-given class's member one symbol ([7e40f83](https://github.com/dabay6/yak-analyzer/commit/7e40f83b665d03e2f6de82c3220b57ad913a3d5d))
* **python:** keep a member of a class given twice one symbol ([ea2be51](https://github.com/dabay6/yak-analyzer/commit/ea2be51c7ff4645b71e516961e30ca94a6aef4b0))
* **python:** let a later project star import give a built-in's name ([4ce94c1](https://github.com/dabay6/yak-analyzer/commit/4ce94c153e01d1b229be41e455d3e6a65882af94))
* **python:** name a receiver's call from the file it is in ([8277529](https://github.com/dabay6/yak-analyzer/commit/8277529c08faee9a91ed115f01dbc79534e0e8d0))
* **python:** record attributes assigned inside tuple targets ([afc31c6](https://github.com/dabay6/yak-analyzer/commit/afc31c660d0851bfd1f15ecb877d6396bc68f602))
* **python:** spoil only the names a tuple target binds ([5c58308](https://github.com/dabay6/yak-analyzer/commit/5c58308e3699e118ed9da0a429eb79a93371caa6))
