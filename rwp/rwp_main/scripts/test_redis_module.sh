#!/usr/bin/env bash

set -euo pipefail

R="docker exec ${CONTAINER:-cache-ci} redis-cli -a ${REDIS_PW:-ci-password} --no-auth-warning"
eq() { [[ "$1" == "$2" ]] || {
  echo "FAIL: got '$1', want '$2'" >&2
  exit 1
}; }
eq "$($R session.update nobody sid-0)" NOT_FOUND

# First login.
eq "$($R session.login u1 sid-1 20 42)" OK
eq "$($R session.update u1 sid-1)" 42

# Second login invalidates the first token.
eq "$($R session.login u1 sid-2 20 84)" OK
eq "$($R session.update u1 sid-1)" STALE
eq "$($R session.logout u1 sid-1)" STALE

# The new session is still valid.
eq "$($R session.update u1 sid-2)" 84
eq "$($R session.logout u1 sid-2)" OK
eq "$($R session.update u1 sid-2)" NOT_FOUND
eq "$($R session.logout u1 sid-2)" NOT_FOUND

# Refresh after 20 requests.
eq "$($R session.login refresh-user refresh-sid 20 77)" OK
for _ in $(seq 1 19); do
  $R session.update refresh-user refresh-sid >/dev/null
done
eq "$($R session.update refresh-user refresh-sid)" REFRESH

# Key expiry.
$R session.login u2 sid-3 1 7 >/dev/null

# TTL test
ttl="$($R pttl user_session_u2)"
((ttl > 0)) || {
  echo "FAIL: session has no TTL" >&2
  exit 1
}
echo "redis module OK"
