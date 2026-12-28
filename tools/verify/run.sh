#!/usr/bin/env bash
# Compares the numbers of the live page and of all dossiers with a calculation that shares no code with the project.
set -uo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.cargo/bin:$HOME/.cargo/llvm-mingw/bin:$PATH"
here=tools/verify; out=target/verify
# The Python of the project, if it is set up (see tools/requirements.txt).
py="${PYTHON:-python}"; for p in .venv/Scripts/python.exe .venv/bin/python; do [ -z "${PYTHON:-}" ] && [ -x "$p" ] && py="$p"; done
mkdir -p "$out/dossiers"; rm -f "$out"/check_*.txt "$out"/*.new.json "$out"/dossiers/*.pdf
curl -s -o /dev/null http://127.0.0.1:4173/ || { echo "Start the site first: node tools/serve.mjs"; exit 2; }
# Four groups, a few browsers in each: all at once would choke a small computer.
node $here/collect.mjs world "$out/world.new.json" &
for c in uzbekistan united-states eritrea poland; do node $here/collect.mjs ladder "$out/ladder-$c.new.json" $c & done; wait
node $here/collect.mjs sort "$out/sort.new.json" &
n=0; for q in "" "?c=uzbekistan,kazakhstan,kyrgyzstan,tajikistan" "?c=kosovo" "?c=uk,cote-d-ivoire" "?c=drc,france,brazil"; do n=$((n+1)); node $here/collect.mjs compare "$out/compare-$n.new.json" "$q" & done; wait
# Text on other text. Every list is a browser of its own, four at a time.
overlaps() { node tools/bench.mjs http://127.0.0.1:4173/data --size=2000x1000 --dpr=1 "--run=$(cat $here/text.js; sed "s/\[WIDTHS\]/[$1]/" $here/overlaps.js)@@800" | grep "^run" > "$out/check_overlaps_$2.txt"; }
overlaps 1920,1472,1200 wide & overlaps 1024,820,768 middle & overlaps 412,390 phone & overlaps 360,320 narrow & wait
halls() { node tools/bench.mjs http://127.0.0.1:4173/data --size=2600x1400 --dpr=1 --reduced "--run=$(cat $here/text.js; sed "s/WIDTHS/[$1]/" $here/halls.js)@@800" | grep "^run" > "$out/check_halls_$2.txt"; }
halls "[1920,1080],[1920,950],[1440,900]" wide & halls "[1472,750],[1366,650],[1280,720]" laptop & halls "[1024,768],[820,1180],[768,1024]" tablet & halls "[2560,1300],[1280,585],[800,600]" other & wait
halls "[412,915],[390,844],[390,664]" phone & halls "[375,667],[360,640],[320,568]" narrow & halls "[844,390],[736,375],[667,375]" side & halls "[981,500],[1178,600],[740,360]" zoom & wait
node $here/collect.mjs mixer "$out/mixer.new.json" & node $here/collect.mjs moved "$out/moved.new.json" &
DOSSIER_OUT="$(cygpath -m "$PWD" 2>/dev/null || pwd)/$out/dossiers" cargo test -q -p atlas --features ssr --lib export_all -- --ignored > "$out/export.log" 2>&1 || { cat "$out/export.log"; exit 1; }
wait
check() { "$py" "$here/$1.py" "${@:2}" > "$out/$1.txt" 2>&1; }
check check_world "$out" &
check check_countries target/site/country "$out" &
check check_regions target/site &
check check_structure target/site &
check check_compare "$out" &
check check_weights "$out" &
check check_dossiers "$out/dossiers" &
wait
bad=0
for f in "$out"/check_*.txt; do
  last=$(grep -E "BAD [0-9]+" "$f" | tail -1)
  echo "$(basename "$f" .txt): ${last:-no result}"
  [[ "$last" =~ BAD\ 0($|[^0-9]) ]] || { bad=1; grep -E "^BAD|Error" "$f" | head -3; }
done
exit $bad
