#!/bin/bash
# go-live.sh <commit>: the one way code reaches the app (CLAUDE.md, "When each check runs").
# Pushes the commit to test/next, waits for CI and the full click test there, pushes the same
# commit to main and waits for its Release (about 45 minutes in all; run it in the background).
# Then the real database follows by itself (database.yml), and its one line is shown.
# What failed is shown from its log. After it: python tools/update-desktop.py.
R=attia-abdallah/wameedh-app
C=$(git rev-parse --verify "$1^{commit}") || exit 1
of() { gh run list -R $R --commit "$C" --workflow "$1" --branch "$2" --json status,conclusion,databaseId -q '.[0]|"\(.status) \(.conclusion) \(.databaseId)"' 2>/dev/null; }
why() { gh run view -R $R "${1##* }" --log-failed 2>/dev/null | cut -f1,3- | grep -vE '^\S+\s+\S+Z\s*$' | tail -120; }
# The main folder follows main, so whoever opens it (another AI too) reads today's documents.
# Only forward, and never over a change somebody made there.
follow() {
  local top; top=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")
  git -C "$top" fetch -q origin main
  if [ -z "$(git -C "$top" status --porcelain)" ] && git -C "$top" merge -q --ff-only origin/main; then echo "the main folder is on it too"
  else echo "the main folder was NOT moved to it: look at git -C \"$top\" status"; fi
}
# The updates of the real database for this commit: one line, or what stopped, or the click it waits for.
database() {
  local r id
  for _ in $(seq 60); do
    r=$(gh run list -R $R --workflow Database --branch main --limit 20 --json displayTitle,status,conclusion,databaseId -q "[.[]|select(.displayTitle|endswith(\"$C\"))][0]|\"\(.status) \(.conclusion) \(.databaseId)\"" 2>/dev/null)
    id=${r##* }
    case "$r" in
      "completed success"*) gh run view -R $R "$id" --log | grep -oE 'RESULT: .*' | tail -1; return 0;;
      completed*) echo "the database job stopped: https://github.com/$R/actions/runs/$id"; why "$r"; return 1;;
      waiting*) echo "an update could lose data and waits for abdallah's click: https://github.com/$R/actions/runs/$id"; return 1;;
    esac
    sleep 20
  done
  echo "the database job hasn't ended after 20 minutes: https://github.com/$R/actions"; return 1
}
git fetch -q origin main && git merge-base --is-ancestor origin/main "$C" || { echo "main has commits this one doesn't: merge it first"; exit 1; }
git push origin "$C:refs/heads/test/next" || exit 1
sleep 90
while :; do
  a=$(of CI test/next); b=$(of Clicks test/next)
  for r in "$a" "$b"; do
    case "$r" in "completed success"*|queued*|in_progress*|waiting*|pending*|"") ;; *) echo "test/next: CI ${a% *}, Clicks ${b% *}"; why "$r"; exit 1;; esac
  done
  case "$a$b" in "completed success "*"completed success "*) break;; esac
  sleep 30
done
echo "test/next passed"
git push origin "$C:main" || exit 1
sleep 60
while :; do
  r=$(of Release main); m=$(of CI main)
  case "$r" in "completed success"*) echo "live: ${C:0:7}"; follow; database; exit;; completed*) echo "Release: ${r% *}"; why "$r"; exit 1;; esac
  case "$m" in "completed success"*|queued*|in_progress*|waiting*|pending*|"") ;; *) echo "CI on main: ${m% *}"; why "$m"; exit 1;; esac
  sleep 30
done
