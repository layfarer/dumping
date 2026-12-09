#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$ROOT"

REBUILD=0

case "${1:-}" in
"")
  ;;
--rebuild)
  REBUILD=1
  ;;
-h | --help)
  echo "Usage: $0 [--rebuild]"
  exit 0
  ;;
*)
  echo "Unknown option: $1" >&2
  echo "Usage: $0 [--rebuild]" >&2
  exit 1
  ;;
esac

if [[ $# -gt 1 ]]; then
  echo "Too many arguments" >&2
  echo "Usage: $0 [--rebuild]" >&2
  exit 1
fi

if [[ ! -f .env ]]; then
  cp .env.example .env
  echo "Created .env from .env.example"
fi

if ((REBUILD)); then
  echo "Rebuilding Docker images..."
  docker compose up -d --build --wait
else
  echo "Starting services without rebuilding..."
  docker compose up -d --wait
fi

if ! docker compose exec -T postgres psql -U username -d postgres -tAc \
  "SELECT 1 FROM pg_database WHERE datname = 'auth'" | grep -q 1; then
  docker compose exec -T postgres createdb -U username auth
fi

exec "$ROOT/ingress/scripts/run_server.sh"
