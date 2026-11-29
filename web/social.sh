#!/usr/bin/env bash
# Renders web/social.png, the 1280×640 picture that link previews and the
# GitHub repo card show: the logo in the app's Phase colors on the right, the
# name and what it does on the left, everything at least 40 px from the edges.
# Needs ImageMagick 7 (`magick`); the text is set in the KaTeX fonts from
# assets/fonts.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --example icon
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

main=assets/fonts/KaTeX_Main-Regular.ttf
math=assets/fonts/KaTeX_Math-Italic.ttf
white='#f2f2f2'
grey='#a6a6a6'
accent='#ff7a45'

# The logo: z^3 on the Power example's grid, as in the app with Phase coloring,
# 560 px to fill the height inside the border. It is narrower than tall, so
# against the right edge of the picture it ends about as far from it as the
# text starts from the left.
target/debug/examples/icon "$tmp/logo.png" 560 4 0.98 '#ex=power&res=3&color=phase'

text() {  # out, font, size, color, text
  magick -background none -fill "$4" -font "$2" -pointsize "$3" label:"$5" "$1"
}
text "$tmp/title1.png" "$main" 84 "$white" 'Conformal Map'
text "$tmp/title2.png" "$main" 84 "$white" 'Visualizer'
# "Type any f(z) and watch the plane bend.", with f and z in math italic.
text "$tmp/t1.png" "$main" 34 "$white" 'Type any '
text "$tmp/t2.png" "$math" 34 "$white" 'f'
text "$tmp/t3.png" "$main" 34 "$white" '('
text "$tmp/t4.png" "$math" 34 "$white" 'z'
text "$tmp/t5.png" "$main" 34 "$white" ') and watch the plane bend.'
magick "$tmp"/t1.png "$tmp"/t2.png "$tmp"/t3.png "$tmp"/t4.png "$tmp"/t5.png \
  -background none -gravity south +append "$tmp/tagline.png"
text "$tmp/sub1.png" "$main" 28 "$grey" 'Live on the GPU, in your browser'
text "$tmp/sub2.png" "$main" 28 "$grey" 'or on your desktop.'
text "$tmp/url.png" "$main" 28 "$accent" 'frederiksemmel.github.io/holomorphic-visualizer'

magick -size 1280x640 xc:black \
  "$tmp/logo.png" -gravity east -geometry +0+0 -composite \
  -gravity northwest \
  "$tmp/title1.png" -geometry +72+118 -composite \
  "$tmp/title2.png" -geometry +72+212 -composite \
  "$tmp/tagline.png" -geometry +74+334 -composite \
  "$tmp/sub1.png" -geometry +74+392 -composite \
  "$tmp/sub2.png" -geometry +74+430 -composite \
  "$tmp/url.png" -gravity southwest -geometry +74+56 -composite \
  -depth 8 web/social.png
echo web/social.png
