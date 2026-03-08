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

> Run the formatting, checking and testing procedures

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
mask format \
  && mask test \
  && mask check
```

## doc

> Build the documentation and host it locally

The auto regeneration of the documents when a change happens is done via the
[cargo-watch](https://watchexec.github.io/#cargo-watch) tool.

📝 Note that the dependencies of the project are ignored for the documentation

The generated documentation site is hosted with [browser-sync](https://browsersync.io/) tool.
This tool assures that the browser page is reloaded when the documentation is regenerated.

📝 Why is this functionality isn't officially supported: [#4966](https://github.com/rust-lang/cargo/issues/4966)

```sh
echo "Open the documentation site via this link: http://localhost:3000/onshape_cli/index.html"
cargo watch -x "doc --no-deps" & \
browser-sync start --server target/doc --files "target/doc/**/*.html" --directory --no-open
```

## install-doc-deps

> Install the required dependencies to run the doc task

```sh
cargo install cargo-watch
npm install -g browser-sync
```


## config-schema-gen

> Generate the JSON schema for the configuration file.

Because the configuration should be modifiable from a Python script, the configuration schema
should be available for the user to be able to import and export data from the configuration file.

The following command can be run to regenerate the schema when a changed happened in the configuration
file's structure:

💡 Maybe look into how to do this automatically in the future 🤔

```sh
cargo run --bin generate_schema > config.schema.json
```
