# backend — APIs, services and workers without their own UI

## Boss
- Cut by contract: the endpoint or message shape first, then the code behind it, then the callers.
- A schema change is its own slice, merged before the code that needs it, and written so the old code keeps working while it rolls out (add first, switch, remove later).
- Name the compatibility promise in the brief: which clients exist and whether they may break.
- For anything that touches real data, queues or third-party APIs, say in the brief what the worker may call for real and what must be faked.
- State kept in two places with no shared transaction (your database and another system): the brief or the design says how they are reconciled (the wanted state, the apply step, a "not applied yet" mark, what happens on a partial failure), what is serialized and by which lock, and lists every lifecycle path (create, change, disable, delete of each object) with a test for each.
- Tell the user what a merge needs at deploy time: migrations, new environment variables, a backfill, the order of steps.

## Worker
- Call the real endpoint (curl or the project's client), not only the unit: status codes, error bodies, headers.
- Try bad input: missing and extra fields, wrong types, empty and huge values, the same request twice, a request with no credentials or with someone else's.
- Every new endpoint needs an authorization check and a test that the wrong user is refused.
- Writes that can be retried should be safe to repeat; outgoing calls need a timeout and a decided behaviour on failure.
- Migrations: run them forward on a copy that has data and, where the project has down migrations, back. Avoid long locks on big tables.
- Look at the queries a change makes: one per item of a list is the usual slow path. Lists need a limit or pagination.
- Concurrency: one coarse lock with one rule beats row locks added case by case; every lock you add needs its order against the others written down, or it is the next deadlock.
- Logs and errors must not carry secrets, tokens or personal data.
- New configuration gets a default or a clear startup error, and a line in the project's example config.

## Reviewer
- Start the service and call every endpoint the task changes: the main case, each refusal the task names, and what an existing client got before (the same fields, the same codes).
- Call each new path without credentials, as another user, and with an object that is not the caller's: the server must refuse.
- Send what a client can really send: empty, too long, quotes, path characters. A 500 or an unescaped echo is a finding.
- A migration: run it on a copy, run it twice, and start the previous version of the code against it if the two must live together.
- State kept in two systems: make the other side fail and look at what is left; repeat the request and see that nothing is done twice.
- Say first in `Coverage` what needed a database or a network you did not have.
