#!/bin/bash
# Runs the app's self-test. Meant for a throwaway CI Mac: it grants itself
# permissions, moves the pointer and types.
set -euo pipefail
cd "$(dirname "$0")/.."

if [ -z "${CI:-}" ]; then
  echo "This takes over the Mac it runs on. Set CI=1 if that's what you want." >&2
  exit 1
fi

export E2E_FOLDER="$PWD/e2e-results"
mkdir -p "$E2E_FOLDER"
cargo build -p trackpad-controls --features e2e,tauri/custom-protocol
binary="$PWD/target/debug/trackpad-controls"

# The self-test runs from this shell, which the runner image already trusts.
# Naming the binary as well covers images that don't.
database="/Library/Application Support/com.apple.TCC/TCC.db"
for service in kTCCServiceAccessibility kTCCServicePostEvent kTCCServiceScreenCapture; do
  sudo sqlite3 "$database" "INSERT OR REPLACE INTO access
    (service, client, client_type, auth_value, auth_reason, auth_version, flags)
    VALUES ('$service', '$binary', 1, 2, 4, 1, 0);" || echo "Couldn't grant $service."
done

"$binary" 2>&1 | tee "$E2E_FOLDER/log.txt" &
pid=$!
( sleep 180; echo "Timed out."; pkill -f "$binary" ) &
wait $pid
