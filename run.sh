RES=${1:-"$PWD/pack"}
RES=$(readlink -f "$RES")

TSV="$(find "$RES" -type f -name '*.tsv' -print | head -n 1)"
LUA="$RES/layers.lua"

OUT=/tmp/1
mkdir -p "$OUT"

echo "RES=$RES"
echo "OUT=$OUT"

TMP_SVG="$RES/__1.svg"
TMP_FONTCONFIG="$OUT/fonts.conf"

printf '<?xml version="1.0"?>\n<!DOCTYPE fontconfig SYSTEM "fonts.dtd"><fontconfig><dir>'$RES'</dir></fontconfig>' > "$TMP_FONTCONFIG"

while read -r line; do
  echo "$line"
  IFS=$'\t'
  set -f
  set -- $line
  set +f
  lua "$LUA" "$@" > "$TMP_SVG"
  SOURCE_DATE_EPOCH=0 FONTCONFIG_FILE="$TMP_FONTCONFIG" rsvg-convert "$TMP_SVG" -f pdf > "$OUT/__1.pdf"
  qpdf --deterministic-id "$RES/frame-1.pdf" --overlay "$OUT/__1.pdf" -- "$OUT/$1.pdf"
  rm "$OUT/__1.pdf"
done < "$TSV"

rm -f "$TMP_SVG" "$TMP_FONTCONFIG"
