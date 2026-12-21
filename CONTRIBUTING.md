# Contributing to yandex-wiki-cli

## First pull request

Skip this section for an existing repository. A newly generated project
starts on `feat/initial-setup` with no commits. If you skipped Git setup,
first run `git init -b main` and `git switch -c feat/initial-setup`.

Create a GitHub repository with a starter README on `main` and no other
files. This gives the first PR a base. Review the generated files, including
hidden files, before staging. Replace `OWNER` with your GitHub account or
organization.

```sh
git status --short --branch
git add .
git diff --cached --check
git diff --cached
git commit -m "feat: initialize project"
git remote add origin https://github.com/OWNER/yandex-wiki-cli.git
git fetch origin
git merge --allow-unrelated-histories --no-commit origin/main
```

The two READMEs usually conflict. Edit `README.md` to preserve the project
instructions and any useful remote content. Remove conflict markers and
review `git status` for any other conflicts. Once resolved, finish the merge
on the topic branch.

```sh
git add README.md
git diff --cached --check
git commit -m "chore: integrate repository baseline"
git push -u origin feat/initial-setup
```

Open the first PR with the title `feat: initialize project`.

## Everyday workflow

Read [AGENTS.md](AGENTS.md) and follow the [Git workflow](agents/rules/git-workflow.md).
Use [English Conventional Commits](agents/rules/naming.md) for commits and PR
titles. Work on one topic per branch, for example `fix/empty-input`.

Run the [project checks](README.md), review the staged diff and describe your
verification in the PR. Update the [English](README.md) and [Russian](README.ru.md) READMEs and
the [changelog](CHANGELOG.md) for user-visible changes.

Open a pull request against `main`. Never commit or push directly to `main`.
A maintainer reviews the result and selects **Squash and merge** manually.
Do not enable auto-merge. Repository owners should configure branch protection
to require pull requests and passing checks. These files alone do not enforce
GitHub settings.

## Local push guard

Review [.githooks/pre-push](.githooks/pre-push) before enabling it in a fresh clone.
If you have no custom hook manager, run `git config --local core.hooksPath .githooks`.
The hook checks destination refs and rejects direct pushes to `main`.
For a project first committed on Windows, stage the hook with
`git add --chmod=+x .githooks/pre-push` so Unix clones can run it too.
