// Conventional commits drive release-please's version bumps and CHANGELOG.
// Checked locally by the lefthook commit-msg hook and in CI on PR titles,
// which become the commit subject when a PR is squash-merged.
export default {
  extends: ["@commitlint/config-conventional"],
  rules: {
    "header-max-length": [2, "always", 100],
    "type-enum": [
      2,
      "always",
      [
        "feat",
        "fix",
        "docs",
        "style",
        "refactor",
        "perf",
        "test",
        "build",
        "ci",
        "chore",
        "deps",
        "revert",
      ],
    ],
  },
};
