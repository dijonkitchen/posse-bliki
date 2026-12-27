# 2026-12-26 — CI merges Dependabot PRs once every job passes

- Date: 2026-12-26
- Status: Accepted; amends [2026-10-14-supply-chain-pinned-actions](2026-10-14-supply-chain-pinned-actions.md)
  (who reviews a Dependabot PR before it merges)
- Decided by: JC, who picked "Merge job at the end of CI"
  over recreating the weekly review or merging by hand,
  after Claude found the weekly review had never run on its schedule.

## Context

Dependabot opens version updates on the 1st of each month,
once a release has aged seven days (`.github/dependabot.yml`),
and security updates as soon as an alert is raised.
"The `cooldown` option is only available for *version* updates, not *security* updates"
([GitHub: Dependabot options reference](https://docs.github.com/en/code-security/reference/supply-chain-security/dependabot-options-reference)).
Since 2026-11-05 a scheduled Claude task was meant to merge them
every Monday when CI was green.
It ran once, as a test on 2026-11-05 (#49, #54, #70),
and never again: the schedule didn't fire, and nothing recorded an error.
#111 to #114, opened 2026-12-01, passed CI that day
and were still open 18 days later,
when the weekly web developments scan noticed them.
A scheduled task that never starts posts nothing,
which looks the same as a quiet week.

GitHub's documented way to merge Dependabot PRs on their own
is a workflow that turns on auto-merge,
and it says to also turn on "Require status checks to pass before merging",
since auto-merge only waits for required checks
([GitHub: Automating Dependabot with GitHub Actions](https://docs.github.com/en/code-security/tutorials/secure-your-dependencies/automate-dependabot-with-actions)).
The main branch's ruleset requires no status checks.
Required checks would mean commits must
"be pushed to another branch and then merged"
or pass the checks before they're pushed
([GitHub: About protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)),
and Obsidian Git pushes each vault backup straight to main
([ADR 2026-11-14-vault-at-repo-root](2026-11-14-vault-at-repo-root.md)).

## Decision

- A `dependabot-merge` job at the end of `.github/workflows/ci.yml`
  squash-merges the PR with
  `gh pr merge --squash --match-head-commit <sha> <url>`.
- It runs only on PRs Dependabot opened from this repository,
  and only when every other job in CI has passed:
  its `needs` lists every job.
- `--match-head-commit` refuses the merge
  if the branch moved after the run started,
  so only the commit CI checked can land.
- It checks nothing out, so it runs no repository code.
  It alone gets `contents: write` and `pull-requests: write`.
  Runs Dependabot triggers get a read-only token
  unless the `permissions` key raises it
  ([GitHub: Troubleshooting Dependabot on GitHub Actions](https://docs.github.com/en/code-security/reference/supply-chain-security/troubleshoot-dependabot/dependabot-on-actions)).
- `tests/harness/supply_chain.rs` fails if the job stops needing
  any other CI job, so a check added later is waited for too,
  or if it would run on PRs that Dependabot didn't open.
- The weekly scheduled review is retired.

## Consequences

- A Dependabot PR merges about three minutes after it opens,
  once CI is green.
  A version update's release has still aged at least seven days.
  A security update's hasn't: it can land minutes after the fix is released,
  where the weekly review would have merged it within a week.
- No person reads a bump before it merges; CI is the review.
  An action's SHA still changes only through a PR,
  but that PR is checked by CI, not by a person
  (ADR 2026-10-14-supply-chain-pinned-actions said "a reviewed PR").
  For version updates the seven-day cooldown stays the guard
  against a hijacked release; a security update has only CI.
- A PR whose CI fails stays open, and nothing retries it.
  The weekly web developments scan reports Dependabot PRs
  older than a week.
- The job doesn't wait for the Socket Security and CodeQL checks,
  which run as separate apps, not in CI.
- The merge is made with the workflow's token, and
  "events triggered by the `GITHUB_TOKEN` will not create a new workflow run"
  ([GitHub: GITHUB_TOKEN](https://docs.github.com/en/actions/concepts/security/github_token)).
  So a Dependabot merge doesn't run CI on main or deploy.
  The daily rebuild at 06:17 UTC deploys it,
  and the next push runs CI.
- CI checks the PR merged with main as main was when the run started.
  If someone pushes to main in the three minutes after that,
  the merge combines the two unchecked.
  Bumps touch only workflows, the toolchain and lockfiles,
  so a clash with a note is unlikely, and the next push's CI would show it.
- Day to day, nothing changes.

## Alternatives considered

- **Recreate the weekly scheduled review.** No code,
  and an agent can close superseded PRs and explain a failure.
  But it's the same kind of moving part, outside the repository,
  that failed without a sound for six weeks.
- **GitHub auto-merge**, GitHub's documented pattern.
  It needs required status checks on main,
  which would block Obsidian Git's backups unless JC bypassed them.
- **Merge by hand.** No code, a few PRs on the 1st of each month,
  but it depends on remembering, which is what the review was for.
- **Leave security updates for a person.** A hijacked fix would get a look,
  but every real fix would wait for someone to merge it,
  the wait this change removes.
- **Also wait for Socket Security.** It flags malicious npm releases,
  but CI would depend on a third-party app's check name
  and have to poll for its result.
