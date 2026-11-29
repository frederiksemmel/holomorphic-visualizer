#!/usr/bin/env python3
"""Renders the animations in the README with the visualizer's recording mode
(see "Recording clips and stills" in the README).

    cargo build --release
    python3 examples/readme-gifs.py            # all of them
    python3 examples/readme-gifs.py escher     # just some

Each clip moves between a few states, eased in and out. The recorder changes
things at a steady rate between keyframes, so this writes a keyframe every
1/15 s along the easing. Framings are given for a 1080 pixel high frame, and
scaled to the size of the GIF.
"""

import math
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BINARY = os.path.join(ROOT, "target", "release", "conformal-visualizer")
FPS = 12
STEPS_PER_SECOND = 15


def bend(base, start, end, end_closer):
    """Holds the source grid, bends it into its image while the camera moves
    from `start` to `end`, pushes in a little to `end_closer`, and bends back."""
    source, image = {"t": 0, "view": start}, {"t": 1, "view": end}
    return base, [(0, source), (1, source), (3, image),
                  (2, {"t": 1, "view": end_closer}), (2.5, source), (0.5, source)]


MOBIUS = "ex=mobius&grid=-2.2843,3.7655,-1.9512,2.808&res=3"
ESCHER_ZOOM = [0, 0, 220]
SQUARE_AWAY = {"t": 1, "grid": [0.2, 1.2, -0.5, 0.5], "view": [-0.3, 0, 300], "sview": [0.15, 0, 300]}
SQUARE_ON_POLE = {"t": 1, "grid": [-1.5, -0.5, -0.5, 0.5], "view": [1.0, 0, 90], "sview": [0.15, 0, 300]}

# name: (path, width, height, (base fragment, [(seconds, state), ...]))
CLIPS = {
    "preview": ("web/preview.gif", 420, 420,
                bend(MOBIUS, [-0.74, -0.43, 150], [1.6, -0.15, 240], [1.6, -0.15, 265])),
    "mobius": ("examples/mobius.gif", 640, 360,
               ("ex=mobius&res=3&split=1", [(0, SQUARE_AWAY), (1, SQUARE_AWAY), (4, SQUARE_ON_POLE),
                                            (1.5, SQUARE_ON_POLE), (3, SQUARE_AWAY), (0.5, SQUARE_AWAY)])),
    "escher": ("examples/escher.gif", 640, 360,
               bend("ex=escher", [6.5, -0.125, 148], [0.4, 1.0, 340], [0.4, 1.0, 360])),
    "escher-zoom": ("examples/escher-zoom.gif", 640, 360,
                    ("ex=escher&grid=-80,-1,-3,3.25",
                     [(0, {"t": 1, "view": ESCHER_ZOOM}), (1, {"t": 1, "view": ESCHER_ZOOM}),
                      (4, {"t": 1, "view": [0, 0, 220 * math.exp(9)]}),
                      (0.5, {"t": 1, "view": [0, 0, 220 * math.exp(9)]}),
                      (4, {"t": 1, "view": ESCHER_ZOOM})])),
    "power": ("examples/power.gif", 420, 524,
              bend("ex=power&res=3", [-0.75, 0, 400], [0.5, 0, 232], [0.5, 0, 248])),
    "exponential": ("examples/exponential.gif", 420, 420,
                    bend("ex=exp&res=3", [0, 0, 160], [0, 0, 175], [0, 0, 190])),
    "sine": ("examples/sine.gif", 420, 420,
             bend("ex=sine&grid=-1.5708,1.5708,-1.4,1.4&res=3", [0, 0, 290], [0, 0, 215], [0, 0, 230])),
    "joukowski": ("examples/joukowski.gif", 420, 420,
                  bend("ex=joukowski&res=3", [0, 0, 215], [0, 0, 120], [0, 0, 128])),
}


def keyframes(base, segments, scale):
    ease = lambda s: (1 - math.cos(math.pi * s)) / 2
    lerp = lambda a, b, e: a + (b - a) * e

    def view(a, b, e):
        zoom = scale * math.exp(lerp(math.log(a[2]), math.log(b[2]), e))
        return f"{lerp(a[0], b[0], e):.6g},{lerp(a[1], b[1], e):.6g},{zoom:.6g}"

    state, time, frames = segments[0][1], 0.0, []
    for seconds, target in segments[1:]:
        steps = max(1, round(seconds * STEPS_PER_SECOND))
        for i in range(steps + 1):
            e = ease(i / steps)
            parts = [base, f"t={lerp(state['t'], target['t'], e):.5f}",
                     "view=" + view(state["view"], target["view"], e)]
            if "sview" in state:
                parts.append("sview=" + view(state["sview"], target["sview"], e))
            if "grid" in state:
                grid = (lerp(a, b, e) for a, b in zip(state["grid"], target["grid"]))
                parts.append("grid=" + ",".join(f"{x:.5f}" for x in grid))
            frames.append(f"{time + seconds * i / steps:.4f}:#" + "&".join(parts))
        time, state = time + seconds, target
    return list(dict.fromkeys(frames))


def main():
    names = sys.argv[1:] or list(CLIPS)
    for name in names:
        path, width, height, (base, segments) = CLIPS[name]
        frames = keyframes(base, segments, height / 1080)
        command = [BINARY, "--record", os.path.join(ROOT, path),
                   "--size", f"{width}x{height}", "--fps", str(FPS), *frames]
        subprocess.run(command, check=True, stderr=subprocess.DEVNULL)
        print(f"{path}: {os.path.getsize(os.path.join(ROOT, path)) / 1e6:.1f} MB")


if __name__ == "__main__":
    main()
