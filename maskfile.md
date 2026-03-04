# Tasks For My Project

## check

> Check for compile issues and Clippy suggestions

Before running Clippy, we run the [cargo-fix](https://doc.rust-lang.org/cargo/commands/cargo-fix.html) tool.
This tool automatically fixes lint warnings reported by `rustc`. The `--allow-dirty` option is applied, which means
that the code will be fixed even if the working directory is dirty or has staged changes. The output of the tool
(both stdout and stderr) is silenced, because together with the Clippy run it produces duplicated errors and warnings.
Basically, it is a silent fix of fixable issues before the actual check 😉

The Clippy checks run for all targets and features. The `-D warnings` argument assures that Clippy will fail even
on warning. This indicates to the developer that there are still things to do. 😬

```sh
cargo fix --allow-dirty > /dev/null 2>&1
cargo clippy --all-targets --all-features -- -D warnings
```

## test

> Run the tests of the project

```sh
cargo test
```

## format

> Format all the code

```sh
cargo fmt
```

## verify

> Runs the formatting, checking and testing procedures

This task leveraging other tasks defined for this project to verify if the code functionality and quality.

1. It runs the formatting task.
2. It runs all the tests in the code base.
3. It runs the code linting and compilation checks.

The `set -e` command is used, so that the whole task fails immediately after a subtask failed.

The order matters and chosen so that the task fails depending on the severity of the issue. Compilation and
testing issues will make the task fail before the code checks (those would also fail because of the same reason
anyway 🤷‍️).

⚠ The tasks clears the console so that it is easier to browse the output.

```sh
clear
set -e
mask format
mask test
mask check
```
