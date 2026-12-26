#!/usr/bin/env bash
# Compares the numbers of the live page and of all dossiers with a calculation that shares no code with the project.
set -uo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.cargo/bin:$HOME/.cargo/llvm-mingw/bin:$PATH"
here=tools/verify; out=target/verify; table=data/processed/gairi-2026.csv; py="${PYTHON:-python}"
mkdir -p "$out/dossiers"
curl -s -o /dev/null http://127.0.0.1:4173/ || { echo "Start the site first: node tools/serve.mjs"; exit 2; }
for job in weights reform goal story leaders rest; do node $here/collect.mjs $job "$out/$job.new.json" & done
DOSSIER_OUT="$(cygpath -m "$PWD" 2>/dev/null || pwd)/$out/dossiers" cargo test -q -p terraces --features ssr --lib export_all -- --ignored > "$out/export.log" 2>&1 || { cat "$out/export.log"; exit 1; }
wait
check() { "$py" "$here/$1.py" "${@:2}" > "$out/$1.txt" 2>&1; }
check check_weights $table "$out/weights.new.json" &
check check_reforms $table $table "$out/reform.new.json" &
check check_goals "$out/goal.new.json" &
check check_story_page "$out/story.new.json" &
check check_sentences "$out" &
check check_rest "$out" &
check check_dossiers "$out/dossiers" &
check check_dossiers_map "$out/dossiers" &
wait
bad=0
for f in "$out"/check_*.txt; do
  last=$(grep -E "BAD [0-9]+" "$f" | tail -1)
  echo "$(basename "$f" .txt): ${last:-no result}"
  [[ "$last" =~ BAD\ 0($|[^0-9]) ]] || { bad=1; grep -E "^BAD|Error" "$f" | head -3; }
done
exit $bad
