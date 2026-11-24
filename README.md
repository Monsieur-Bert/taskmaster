# Taskmaster
> Job control daemon, with features similar to supervisor

## Generate development environnement

- Follows the Usage guide describes into `devenv_generator_README.md`,
- Connect to the vm and :
- Register the `~/.ssh/id_ed25519.pub` sshkey into your gitlab account,
- Configure your git account, clone the git project and install the pre-commit configuration,
```bash
git config --global user.name "<change_me>" && \
git config --global user.email "<change_me>" && \
git clone git@github.com:Monsieur-Bert/taskmaster.git && \
cd taskmaster && \
pre-commit install
```
- Connect vs-code to the VM with *vs-code remote-ssh*


## Git Flow
> Main / Develop Branching Workflow

The project follows a two-branch workflow based on main and develop, with each branch serving a specific purpose.

### Branch Responsibilities
- `main`: Represents the stable version of the application. It should only contain reviewed, tested, and production-ready code.
- `develop`: Serves as the integration branch for ongoing development. All new features, improvements, and bug fixes are integrated into this branch before being promoted to main.
Development Workflow

### Workflow steps:

- *Feature development*: Developers create feature or bug-fix branches from develop.
- *Integration into develop*: Once development is complete, a pull request is opened targeting develop. Changes are reviewed and merged into develop.
- *Validation*: The develop branch acts as the integration point where changes can be tested together before being released.
- *Promotion to main*: When develop is considered stable and ready for release, a pull request is opened from develop to main.
- *Final review and release*: The pull request is reviewed to ensure that it originates from develop and that the changes are ready for production. Once approved, it is merged into main using the squash merge strategy.

This approach keeps main stable while allowing continuous integration of new changes into develop. It also provides a clear separation between ongoing development and production-ready code.

## Branches Protection Rules

The following protections are enabled on the `main` and `develop` branches:
- Restrict branch deletion to prevent accidental deletion,
- Require pull requests before merging, including mandatory review and discussion,
- Block direct pushes to ensure that all changes go through the pull request process,
- Allow squash merges on `main` only to maintain a clean and simple commit history. This also makes it easier to revert a change and restore a stable version of main if an issue occurs.

For simplicity, we have chosen not to implement automated workflows to enforce that pull requests targeting main must originate from the develop branch.
Instead, this responsibility is delegated to the pull request reviewer, who must ensure that all pull requests targeting main originate from develop.