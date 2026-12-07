# infra — infrastructure as code, CI/CD and deployment

## Boss
- An agent applies nothing to a real environment: workers prepare and plan, the user applies. Say so in every brief.
- Cut by resource group or pipeline stage, the smallest blast radius first.
- Ask for the plan or dry-run output in the report: that is what the user will read.
- Tell the user what a change costs, what it restarts or replaces, and how to roll it back.
- Secrets are named, never written: where they are stored and who can read them.

## Worker
- Validate and plan (format, lint, validate, a plan or dry run, a rendered template) and read the plan: anything destroyed or replaced must be intended.
- Never run apply, deploy, delete or another state-changing command against a real environment; never edit state by hand.
- Pin the versions of providers, images, actions and modules.
- Least privilege: no wildcard permissions, no public access the task did not ask for.
- A change should be safe to apply twice and safe to stop halfway.
- A pipeline change: run it locally or on a branch if the project allows it, and check the failing path, not only the green one.
- Write down the rollback: what to revert and in what order.

## Reviewer
- Produce the plan (plan, diff, dry run) and read it, not only the change: replacements, deletions, downtime.
- Apply it to the sandbox or local environment the notes name, if there is one, and see that the thing answers.
- Look in the plan output and the logs for secrets, open networks, public buckets, broad roles.
- Run it twice: the second run should change nothing.
- Does the order of changes work for an environment that is live? Say in `Coverage` what could only be read, not run.
