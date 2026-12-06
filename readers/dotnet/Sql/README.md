# yak-reader-sql

yak-analyzer's reader of T-SQL: it reads `.sql` files, from their source alone, and hands
yak-analyzer the stored procedures they declare and the tables they read. It never connects to a
database, runs a script or uses the network.

yak-analyzer starts it as a program of its own, which speaks the reader protocol on its standard
input and output. The package holds a framework-dependent build that runs on the .NET 10 runtime, or
a later one, on any platform:

```sh
dotnet node_modules/@dabay6/yak-reader-sql/reader/yak-reader-sql.dll
```

A store's hand-off file names that command in the reader's entry; yakshaver writes it.

The reader is released on its own, apart from yak-analyzer, from
[`readers/dotnet/Sql`](https://github.com/dabay6/yak-analyzer/tree/main/readers/dotnet/Sql) in the
yak-analyzer repository. A change to the protocol library or the readers' shared settings that
changes what this reader does is noted here, so that it is released.
