#!/bin/bash
# on-github.sh: a feature's heavy checks on GitHub's machines, free since the repo is public
# (abdallah, 29 Dec). Sends the commit you are on to test/<branch>: lint, app and server tests,
# every database test, the secrets scan and the full click test on twelve machines. Then it
# brings the web build they made to target/sites/<branch>, so this PC only takes the photos:
#   bash tools/on-github.sh          (in the background)
#   python tools/check.py --no-build --only photos --photos "<regex>"
# Never to main: that is tools/go-live.sh. Everything sent is public: commit nothing secret.
R=attia-abdallah/wameedh-app
B=$(git branch --show-current); C=$(git rev-parse HEAD)
case "$B" in main|"") echo "not from main or no branch"; exit 1;; esac
[ -z "$(git status --porcelain)" ] || { echo "commit first: what isn't committed wouldn't be tested"; exit 1; }
M=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")
of() { gh run list -R $R --commit "$C" --workflow "$1" --branch "test/$B" --json status,conclusion,databaseId -q '.[0]|"\(.status) \(.conclusion) \(.databaseId)"' 2>/dev/null; }
# Its own test branch only, never main or anyone's: a branch made again from main replaces it.
if git ls-remote --exit-code -q origin "refs/heads/test/$B" >/dev/null && ! { git fetch -q origin "test/$B" && git merge-base --is-ancestor FETCH_HEAD "$C"; }; then
  echo "test/$B on GitHub has other commits: delete that branch there first"; exit 1
fi
git push -q origin "$C:refs/heads/test/$B" || exit 1
sleep 60; bad=0; shown=""; got=""
while :; do
  left=0
  for w in CI Clicks; do
    r=$(of $w)
    case "$r" in
      "completed success"*) ;;
      completed*) case "$shown" in *$w*) ;; *) shown="$shown $w"; bad=1; echo "FAILED $w"; gh run view -R $R "${r##* }" --log-failed 2>/dev/null | cut -f1,3- | tail -150;; esac;;
      *) left=1;;
    esac
    if [ $w = Clicks ] && [ -z "$got" ] && [ -n "$r" ]; then
      T="$M/target/sites/$B.new"; rm -rf "$M/target/sites/$B.new"
      if gh run download -R $R "${r##* }" -n site -D "$T" 2>/dev/null; then
        rm -rf "$M/target/sites/$B"; mv "$T" "$M/target/sites/$B"; got=1; echo "the build is in target/sites/$B: photos can be taken"
      fi
    fi
  done
  [ $left = 0 ] && break
  sleep 30
done
[ $bad = 0 ] && echo "everything passed on GitHub: ${C:0:7}"
exit $bad
