# Persistence

Status: Accepted (foundation)

## Decision
SQLite is the local source of truth. Every schema change is an ordered migration applied transactionally with foreign keys enabled.

## Consequences
The decision is reviewed when its implementation milestone produces measured evidence.
