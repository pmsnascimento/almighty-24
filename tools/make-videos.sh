#!/bin/sh
# Turns the pictures and sounds from `cargo test --release --test videos -- --ignored` into GIF and MP4 files in docs/media.
# Needs ffmpeg. Run it from the repository root.
set -e
out=docs/media
mkdir -p "$out"
for d in windows/target/videos/*/; do
  n=$(basename "$d")
  # MP4 with sound, 360 px wide.
  ffmpeg -y -loglevel error -framerate 20 -i "$d/f%04d.png" -i "$d/audio.wav" -vf "scale=360:-2,format=yuv420p" \
    -c:v libx264 -crf 28 -preset slow -c:a aac -b:a 64k -shortest -movflags +faststart "$out/$n.mp4"
  # GIF without sound for the README, 260 px wide.
  ffmpeg -y -loglevel error -framerate 20 -i "$d/f%04d.png" \
    -vf "fps=12,scale=260:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=96[p];[b][p]paletteuse=dither=bayer:bayer_scale=4" "$out/$n.gif"
done
