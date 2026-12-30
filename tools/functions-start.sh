#!/bin/bash
# functions-start.sh <folder>: every server function built for Vercel (<folder>/**/*.func) starts on
# the Linux Vercel runs them on (Amazon Linux 2023), which is older than GitHub's: a library or a
# newer glibc that isn't there would only show once live. CI runs it on what goes live (ci.yml).
docker run --rm -i -v "$(realpath "$1"):/f:ro" amazonlinux:2023 bash -s <<'IN'
shopt -s globstar  # that Linux has no `find`
n=0; bad=0
for f in /f/**/executable; do
  [ -f "$f" ] || continue
  n=$((n+1)); name=${f#/f/}
  missing=$(ldd "$f" 2>&1 | grep -E "not found|cannot|error")
  # Without Vercel around it, it may stop or wait: what matters is that the system could start it.
  said=$(timeout 3 "$f" 2>&1 </dev/null); how=$?
  if [ -n "$missing" ] || { [ $how -ge 126 ] && [ $how -ne 143 ]; }; then bad=1; echo "FAILED $name ($how): $missing $said"
  else echo "starts: $name ($how)"; fi
done
[ $n -gt 0 ] || { echo "no function there"; exit 1; }
echo "$n functions"; exit $bad
IN
