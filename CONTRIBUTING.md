# Contributing to CanvasStudio

Bug reports, ideas, translations, add-ons, and code are all welcome. You can write in English or Indonesian.

## Report a bug or suggest an idea

Open an [issue](https://github.com/Lokashaka/CanvasStudio/issues). For a bug, include:

- your CanvasStudio version (**Help > About**) and Windows version,
- the steps that cause it, what you expected, and what happened,
- a screenshot or the file that causes it, if you are happy to make it public.

Found a security problem? Do not open an issue. Follow [SECURITY.md](SECURITY.md).

## Make an add-on

You do not need to change the app to add a feature. Read the [add-on guide](docs/addons.md), then publish your add-on at [canvasstudio.art/addons](https://canvasstudio.art/addons).

## Change the code

1. For anything larger than a small fix, open an issue first so we can agree on the approach.
2. Fork the repository and create a branch.
3. Set up the build by following [Building from source](README.md#building-from-source).
4. Make one change per pull request, and add a test when you fix a bug.
5. Run the tests:

   ```powershell
   cargo test
   cargo run --features selftest
   ```

6. Open the pull request. Explain what changed and why, and add a screenshot if the interface changed.

Interface text is written in Indonesian and translated in `src/lang.rs`. See [Adding interface text](README.md#adding-interface-text).

CanvasStudio is meant to stay light, so please explain why a new dependency is needed before adding one.

## License of your contribution

By contributing, you agree that your work is released under the same [license](LICENSE) as CanvasStudio, MIT with the Commons Clause. Only submit work you have the right to share.

Everyone taking part is expected to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
