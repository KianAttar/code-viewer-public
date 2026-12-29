# Cache the parsed settings

Why the change exists, the approach, what was dropped, what is left out on purpose. This is the opening (stop 0),
voiced as any markdown is.

## Stops

- #shape
- #load
- removed src/settings/old_cache.rs #old-cache
- removed src/settings/load.rs:40-58 #retry
- #tests

## Removed

### #old-cache: Why the old cache went

The old cache was keyed by path only, so two worktrees shared stale entries.

### #retry: The retry loop

Retrying hid a real error; it now fails at once.

## Proofs

- `settings-tests` (passing): `cargo test -p settings` covers a stale entry and two worktrees.
- `reload-page` (not run): open the settings page, edit the file, see it change.

## Answers

### 3 kept

The timeout stays at 5 s, because the slow disk test needs it.

### 5 answered

Yes, the cache is per process, never shared.

## Not toured

- web/core/src/protocol/Settings.ts generated: protocol types regenerated.
- Cargo.lock mechanical: no new dependency, only the lock's order.
- src/settings/log.rs:10-14 left out: a log line, nothing to explain.
