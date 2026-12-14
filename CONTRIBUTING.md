# Contributing to Weedout

Bug reports, documentation improvements and focused fixes are welcome.
If you're planning a new feature, a change to how photos are stored or
a redesign that spans several modules, [open a discussion in an issue](https://github.com/c3d-gg/weedout/issues/new/choose)
first so we can agree on the behavior before you invest time in the implementation.

## Report a problem

Search [existing issues](https://github.com/c3d-gg/weedout/issues) for the same
symptoms. Include the Weedout version, operating system, steps to reproduce,
expected behavior and what you saw instead. For processing problems, include
the model, edge treatment and device the app actually reported.

Use a synthetic example if the problem depends on a photo. Crop or redact
screenshots and logs to remove personal images, filenames and local paths.
For a suspected vulnerability, follow the [security reporting guide](SECURITY.md).

## Make a change

1. Fork the repository, clone your fork and create a branch from `main`.
2. Follow [development setup](docs/development.md) to install dependencies
   and run the app. You can work on the interface and run the default
   tests without a model or GPU.
3. Find the [module that owns the behavior](docs/development.md#where-to-make-a-change).
   For a bug, reproduce it through its public interface and add a regression
   test when practical. Keep the change focused on one problem.
4. If you add, rename or remove files, [update the source inventory](docs/development.md#source-inventory).
   Include the origin, license and required notices for any new dependency
   or asset. Keep local models, generated builds and test photos out of Git.
5. Run the [checks for your change](docs/testing.md). For documentation,
   follow the links and verify edited instructions against the current app.

## Open a pull request

Explain the problem and how the change affects someone using Weedout.
Link the issue if one exists. Include before-and-after screenshots for
visible changes, the checks you ran and any coverage you skipped. Mention
platforms or hardware you couldn't test so reviewers know where to help.
