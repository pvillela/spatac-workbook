# Installing the tools

Three command-line tools come with the workbook:

- [`xlsx-diff`](xlsx-diff.md) compares two versions of a workbook, any workbook.
- [`spatac-investment-plan`](investment-plan.md) extracts the Investment Plan from the
  Spatac workbook.
- [`spatac-check`](check.md) checks the integrity of the Spatac workbook.

They run in a terminal: Command Prompt or PowerShell on Windows, a shell on Linux.

## Download

Each release on the project's
[GitHub releases page](https://github.com/pvillela/spatac-workbook/releases) has two downloads:

- **Windows:** `spatac-workbook-x86_64-pc-windows-msvc-VERSION.zip`. Unzip it, for example into
  `C:\Tools\spatac`.
- **Linux:** `spatac-workbook-x86_64-unknown-linux-gnu-VERSION.tar.gz`. Extract it with
  `tar -xzf …`. It runs on Ubuntu 26.04 and later.

Each download holds the three tools, the licences and the third-party notices.

**Every name carries the release version.** `VERSION` is the release's tag with its dots and
hyphens turned into underscores: release `v1.0.0` gives `xlsx-diff-v1_0_0.exe`,
`spatac-investment-plan-v1_0_0.exe` and `spatac-check-v1_0_0.exe` on Windows (no `.exe` on
Linux), inside `spatac-workbook-x86_64-pc-windows-msvc-v1_0_0.zip`. Two versions of a tool can
then sit side by side. The commands in this guide use version `v1_0_0` as an example: type the
name of your copy.

To run a tool from any folder, add its folder to your `PATH`. Otherwise, give the full path
each time.

## Building from source (for maintainers)

With Rust installed, generate the third-party notices that release builds embed, then build:

```
bash scripts/gen-notices.sh
cargo build --release
```

The notices file is not kept in the repository, so a fresh checkout needs the first command,
and so does any change to the dependencies (`Cargo.lock`). Without it the release build stops
and says so. Debug builds (`cargo build`) do not need it.

The tools are written to `target/release/`, without a version in their names
(`xlsx-diff`, `spatac-investment-plan`, `spatac-check`).

## Help

Every tool explains itself:

```
xlsx-diff-v1_0_0 --help
spatac-investment-plan-v1_0_0 --help
spatac-check-v1_0_0 --help
```
