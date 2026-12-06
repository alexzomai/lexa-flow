# Handbook

## First day

You get a laptop and an account. Ask your buddy for the VPN profile. Read the section on access before you request anything. Your first task is a small fix from the starter board; it goes through a PR like every change.

A PR needs one approval. The author merges. We squash.

## Access

Access is requested in the access tracker, never in chat. Production access (the prod role) is given for one on-call shift at a time and expires by itself. Staging is open to every engineer.

Secrets live in the vault. A secret never goes into a PR, a chat message or a ticket. If one leaks, treat it as an incident (see Incidents) and rotate it first.

## Deploys

We deploy from main, on weekdays between 10:00 and 16:00. A deploy is started by the author of the change after the PR is merged. No deploys on Friday after 14:00.

Every deploy goes to staging first. The canary takes 5% of traffic for 15 minutes. If the error budget burns faster than normal, roll back: rolling back is always allowed and needs no approval.

A hotfix may be deployed outside the window by the on-call engineer; write a line in the incident channel first.

## Incidents

Anyone may declare an incident. The first responder becomes the incident commander (IC) until they hand over. The IC does not debug; the IC coordinates.

Severity: SEV1 is customer data at risk or a full outage, SEV2 is a major feature down, SEV3 is everything else. SEV1 and SEV2 get a postmortem within five working days. Postmortems are blameless.

During an incident, deploys other than the fix are frozen (see Deploys for the hotfix rule).

## On-call

One week, Monday to Monday. The on-call engineer holds the prod role, answers pages within 10 minutes and may wake the secondary. Swaps are arranged between engineers and noted in the schedule.
