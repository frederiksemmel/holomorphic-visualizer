<p align="center">
  <img src="web/icons/icon-512.png" width="128" alt="The logo: a grid bent by z³">
</p>

# Conformal Map Visualizer

**[Open it in your browser →](https://frederiksemmel.github.io/holomorphic-visualizer/)**
or [run it on your computer](#run-it-locally) as a desktop app.

![A grid bending under a Möbius transformation into a flower-shaped hole around its pole, and back](web/preview.gif)

Type any complex function f(z) and watch it bend a grid of the plane, live on
the GPU, in the spirit of 3Blue1Brown's animations. Slide from the identity to
f, drag the parameter p around, and color the lines by where they came from,
by how much f stretches them, or by how far it turns them. Take a composition
like sin(cos(p · z)) apart and watch it built up one layer at a time.

The URL always holds what you're looking at, so you can share a view by
sharing the link (there's also a **Copy link** button). For example:
[Escher's Print Gallery](https://frederiksemmel.github.io/holomorphic-visualizer/#ex=escher),
[exp(1/z) near its essential singularity](https://frederiksemmel.github.io/holomorphic-visualizer/#f=exp%281/z%29&grid=-1,1,-1,1&res=4&color=source&view=0,0,300),
[the Joukowski map stretching a disk](https://frederiksemmel.github.io/holomorphic-visualizer/#ex=joukowski&color=stretch).

It needs WebGPU: Chrome or Edge, Safari 26+, or Firefox 141+ on Windows. On
Linux, Chrome needs `chrome://flags/#enable-unsafe-webgpu`. Without it, run
the [desktop app](#run-it-locally).

## Run it locally

The same visualizer runs as a desktop app, with no browser and no WebGPU
needed. You need [Rust](https://rustup.rs). On Linux, also install the
libraries Bevy builds against (see
[Bevy's list](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md))
and fontconfig. Then:

```sh
git clone https://github.com/frederiksemmel/holomorphic-visualizer
cd holomorphic-visualizer
cargo run --release
```

The first build compiles Bevy, so it takes a few minutes. With
[devenv](https://devenv.sh) or Nix you don't need to install anything by hand:
`devenv shell` provides the toolchain and libraries (see
[Development](#development)).

The app takes a link, or just its `#…` part, so a view shared from the browser
opens the same way: `cargo run --release -- '#ex=escher&color=source'`. Its
**Copy link** button copies a link to the browser version.
It's developed on Linux; Bevy supports macOS and Windows too, but I haven't
tried those.

## Recording clips and stills

The desktop app also records: give it `--record` and a few links as
keyframes, and it renders them to a clip, a GIF or a still. It needs no
display or window, so it runs on a server and is easy to script, by hand or
by an agent:

```sh
cargo run --release -- --record escher.mp4 \
  '0:#ex=escher&grid=-80,-1,-3,3.25&view=0,0,220' \
  '4:#ex=escher&grid=-80,-1,-3,3.25&t=1&view=0,0,220' \
  '14:#ex=escher&grid=-80,-1,-3,3.25&t=1&view=0,0,2.2e11'
```

That bends the grid into Escher's spiral, then zooms into its centre for ten
seconds. A keyframe is `SECONDS:LINK`, where the link is any link the app or
the browser version copies, or just its `#…` part; set up a view in the
browser, copy its link, and paste it in. Between two keyframes the zoom
changes by the same factor every second, and the parameter, the grid, the
position, the resolution and the homotopy `t` change steadily. The formula,
the coloring and the stages keep the earlier keyframe's until the next one. A
keyframe without `t=` plays the bend the app plays when it opens.

The output's extension picks what you get: `.mp4`, `.webm` or `.gif` for a clip
(encoded with [ffmpeg](https://ffmpeg.org), which `devenv shell` provides),
`.png` for a still, and anything else for a folder of numbered PNG frames. A
still of a lone keyframe without `t=` shows the image of the grid:

```sh
cargo run --release -- --record mobius.png --size 1200x800 '#ex=mobius'
```

Options: `--size WxH` (default 1920x1080), `--fps N` (default 60),
`--duration SECONDS` (default: the last keyframe's time) and `--ui` to show
the control window. GIFs get 64 colors, which keeps the lines crisp; for a
small file, keep them to about 400 pixels and 12 frames per second, as the ones
below are.

## Examples

Pick one from the **Example** menu in the control window, or press `e` to step
through them. Each brings its own grid and parameter, and fills in its formula,
which you can then edit (see [Usage](#usage)). The animations use the
default Phase coloring: every point keeps the hue of its angle arg z in
the source grid, so you can see where each direction went. They are made with
the [recording mode](#recording-clips-and-stills) by `examples/readme-gifs.py`.

A Möbius transformation, p · (1 − z)/(1 + z), maps lines and circles to lines
and circles. Here, in the split view (source grid left, image right), a square
slides onto its pole at −1. Its image grows, runs off to infinity, and comes
back from the other side as everything outside four circular arcs:

![A square sliding onto the pole of a Möbius transformation, in the split view](examples/mobius.gif)

The coolest one is M. C. Escher's
[Print Gallery](https://en.wikipedia.org/wiki/Print_Gallery_(M._C._Escher))
(1956): a young man in a gallery looks at a print of a town that contains the
gallery he is standing in. De Smit and Lenstra worked out the math in
[The Mathematical Structure of Escher's Print Gallery](https://pub.math.leidenuniv.nl/~smitbde/papers/2003-de_smit-lenstra-escher.pdf)
(Notices of the AMS, 2003). Escher started from a straight picture that
contains itself, scaled down by 256, and curled it with

$$w \mapsto w^{1/\alpha}, \qquad \alpha = \frac{2\pi i + \log 256}{2\pi i} \approx 1 - 0.8825i,$$

so that one turn around the centre zooms in by 256. His picture contains a copy
of itself shrunk by 22.58 and turned by 157.6°, so it zooms in forever while
circling the origin. The grid here is the straight picture in log coordinates,
w = exp(z): vertical lines are circles around its centre, horizontal lines are
rays. The map draws them the way Escher curled them.

The example zooms by e⁶ ≈ 403 per turn instead of 256:

$$f(z) = \exp\left(\frac{2\pi i\, z}{2\pi i + \log(p\, e^6)}\right), \qquad p = 1.$$

f repeats itself after z moves by 2πi + log(p e⁶), so a circle that leaves one
turn comes back log(p e⁶) further in. With p = 1 that is exactly 6, a whole
number of grid spacings at every resolution, so each circle meets up with
another one. Escher's 256 is p = 256/e⁶ ≈ 0.635, where log 256 ≈ 5.545 and
the circles miss each other.

![Escher's Print Gallery map](examples/escher.gif)

Zoom in on the centre (`ctrl + scroll`) and the spiral keeps going, as far in
as the grid reaches (here from x = −80):

![Escher's Print Gallery map, zoomed in](examples/escher-zoom.gif)

z³ applied to a tall rectangle just right of 0 (the Power example, z^p with
p = 3) wraps the band around the origin:

![z^3](examples/power.gif)

The others: exp(p · z), which wraps a tall strip around the origin; p · sin z,
which lays the strip −π/2 ≤ Re z ≤ π/2 out as confocal ellipses and
hyperbolas; and the Joukowski map z + p / z.

<img src="examples/exponential.gif" width="270" alt="exp(z)"> <img src="examples/sine.gif" width="270" alt="sin z"> <img src="examples/joukowski.gif" width="270" alt="Joukowski map">

## Development

Built with [nannou](https://nannou.cc) 0.20 (on Bevy) and its egui integration.
The dev environment is managed with [devenv](https://devenv.sh); enter it with
`devenv shell`. It provides the Rust toolchain, fontconfig for building, and the
runtime libraries (Vulkan/GL, Wayland, X11) the window needs.

The first build compiles Bevy (~590 crates), so expect a few minutes.

```sh
cargo run --release   # run the visualizer
cargo test            # unit tests (also: `devenv test`)
```

Inside the shell, cargo is limited to 90% of the CPU cores (`CARGO_BUILD_JOBS`).

### Web

```sh
build-web    # build the browser version into web/dist
serve-web    # build it and serve it on http://127.0.0.1:8080
```

To try changes in the browser, run `devenv up`. It rebuilds the fast `web-dev`
profile whenever a source file changes and serves it through Tailscale funnel
on https://beast.cuscus-exponential.ts.net:10000/ until you stop it. Reload the
page once `web-build` has finished.

The release build optimizes the whole program as one unit and then runs
wasm-opt, which takes minutes even after a small change. For trying it out,
`WEB_PROFILE=web-dev` (in nushell: `with-env {WEB_PROFILE: web-dev} { serve-web }`)
builds in seconds after the first time, for a bigger download.

WebGPU needs a secure context, so a phone on the same Wi-Fi gets the fallback
page from `http://<laptop>:8080`. With Tailscale on both, `tailscale serve --bg
8080` serves it over HTTPS on the tailnet.

The app icons in `web/icons` are z³ from the Power example, drawn by
`examples/icon.rs`. `web/icons/render.sh` redraws them. `web/social.sh`
draws `web/social.png`, the picture link previews and the GitHub repo card show,
with the same logo in the app's Phase colors (it needs ImageMagick).

CI (`.github/workflows/web.yml`) builds it for every pull request and publishes
it to GitHub Pages from `master`. nannou is vendored in `vendor/nannou` with
fixes for the web build; see the note in `Cargo.toml`.

The axis numbers and the hover readout are set in two of
[KaTeX](https://katex.org)'s fonts, in `assets/fonts` with their license
(SIL Open Font License 1.1); the control window keeps egui's own font.

### Nix package

The app is also exposed as a devenv output (built with crate2nix):

```sh
devenv build outputs.conformal-visualizer
```

It prints the store path. The binary is `<path>/bin/conformal-visualizer`.

## Usage
* Type any function into the `f(z) =` field, for example `z^2 + p`,
  `p sin(z) / z` or `exp(1/z)`. The picture follows as you type; while a
  formula has an error, the message says where and the last working one stays
  on screen. `Esc` goes back to the example.
    * `z` is the point, `p` the parameter set with the XY pad, plus `i`, `pi`
      (or `π`) and `e`.
    * `+ - * / ^` with the usual precedence; `^` binds tightest, to the right.
      Writing things next to each other multiplies: `2pi i z`, `p sin(z)`.
    * Functions, with parentheses: `exp`, `log` (or `ln`), `sqrt`, `sin`,
      `cos`, `tan`, `sinh`, `cosh`, `tanh`. `log`, `sqrt` and non-integer
      powers use the principal branch, cut along the negative real axis.
      Integer powers like `z^3` or `z^-2` are multiplied out and have no cut.
* Dynamic function eval: the grid is mapped on the GPU. `src/expr.rs` parses
  the formula and translates it into WGSL (`p sin(z)` becomes
  `cmul(p, csin(z))`), and the app rebuilds the grid shader from
  `src/grid.wgsl`, the complex helpers in `src/complex.wgsl` and the generated
  `f` (with the stage before it, for a stage), which Bevy recompiles. Only
  formulas that parse are sent to the GPU,
  and the tests compile the code generated for a range of formulas with naga.
  The CPU evaluates the same parse tree, with the same branch cuts, only for
  the few points the mouse needs, such as which grid border is under it or
  what landed under the cursor.
* Zoom as far as you like. The CPU works in f64, but WebGPU has no f64, and
  the f32 of the shader would turn the grid blocky from a zoom of about 1e7.
  So past 1e5 the CPU finds the grid point at the window centre and hands the
  shader a cubic that follows the map around it, on small numbers, as deep
  fractal zooms do (`src/patch.rs`). It takes the zoom to about 1e13 at
  |z| = 1, and much further near the origin.
    * Where several points land at the window centre (`z^2` has two), only one
      of them is followed, so the lines of the others disappear from 1e5 on.
    * At a critical point, or wherever the map bends too much across the
      window for a cubic, the grid stays as the shader draws it.
* Stages take a function apart into the steps that build it. The app reads
  them off the formula: `sin(cos(p * z))` has the stages `p·z`, `cos(p·z)` and
  `sin(cos(p·z))`.
    * Select a run of stages to choose what the homotopy runs between: from the
      stage before the first one selected, or the identity, to the last one.
      All of them is the whole homotopy, from the identity to f.
    * `1` to `9` picks a stage and `0` selects all. `shift + 1` to `9` makes a
      range from the stage last picked. `,` and `.` move the selection along,
      `shift + ,` and `shift + .` move only its end. In the control window, a
      tap picks a stage and the next tap makes a range with it (or use shift),
      which also reaches stages past 9 and works on a phone.
    * Three ways to play a selection (`t` cycles them). Straight line blends
      directly from one end to the other. Stage by stage plays each stage in
      turn, finishing one before the next begins, so the motion comes to rest
      on every stage and shows it exactly. Overlapping lets the stages run into
      each other: the weights are a partition of unity of quadratic B-splines,
      so they always add up to 1, the next stage is rising before the last has
      finished, and evenly spaced stages go by at an even speed. Only the two
      ends of the selection show exactly; on the way each stage peaks at 3/4.
    * Changing the selection keeps the picture when it can: going on to the
      next stage starts where the last one finished. Otherwise it shows
      finished, so scrubbing back reveals where it came from. If the animation
      is already playing, it goes on from the start of the selection.
    * The formula is walked from the outside in, for as long as exactly one
      operand of a step is built from z. Constants, `p` and a bare `z` belong
      to their step, so `p * z` is one stage and `p * z * z` has the stages
      `p·z` and `p·z·z`. When several operands are built from z, that step
      stays one stage: `sin(z) * cos(z)` can't be split, and neither can the
      Möbius example.
    * The hover readout (`g2(z)` is stage 2, `f(z)` the last), the colors and
      the mouse all follow the homotopy. Stretch and Rotation show the
      composition up to the end of the selection, not its last step alone.
      Editing the formula or picking an example selects all the stages again.
* Color modes (`c` cycles them, or pick one in the control window):
    * **White**: plain lines.
    * **Source**: horizontal lines warm, vertical lines cool, shaded by
      position, so you can follow each line of the grid to its image.
    * **Phase** (the default): the hue of each point is the angle `arg z` of
      where it came from. Peek at the source grid (hold `x`) to see the color wheel, then let
      go to see where each color went.
    * **Stretch**: `|f'(z)|`, how much the map scales lengths near each point.
      Blue shrinks, grey keeps, orange grows.
    * **Rotation**: `arg f'(z)`, how far the map turns directions near each
      point, as a color wheel.

    A conformal map acts near each point like multiplying by `f'(z)`, so Stretch
    and Rotation together show everything the map does locally. The grid
    shows that right angles are kept.
* Behind the grid, a faint grid of the plane itself, numbered along the axes,
  refines and coarsens as you zoom (steps of 1, 2 or 5 times a power of
  ten). When an axis is off screen, its numbers stay at the edge of the
  window.
* Rest the cursor on the canvas for half a second to see what landed under
  it: the point w there and the grid points z that the map sends to w (up to
  three; the Joukowski map has two), with how much f stretches and turns
  near each, `|f'(z)|` and `arg f'(z)`. Dots mark w and each z, joined by a
  line. The CPU finds the z by Newton's method, seeded from a coarse sample
  of the grid. Moving, scrolling or holding a key or button hides it.
* Controls. Most are a mouse drag, a scroll (mouse wheel or touchpad) with a
  modifier, or a key held down while you scroll or just move the mouse:
    * drag or scroll to pan, `ctrl + scroll` to zoom around the cursor, `h` to
      reset the view
    * `shift + scroll` or `shift` + drag moves a border of the grid, wherever
      the map has put it: the one drawn nearest the cursor when `shift` goes
      down, until you let go. Only the part of the motion across the border
      counts: a drag moves it as fast as the mouse, a scroll by grid squares
    * `alt + scroll` or `alt` + drag slides the source grid: the square itself
      moves, and the map draws its image wherever that lands
    * `ctrl + shift + scroll` or `ctrl + shift` + drag makes the grid finer
      or coarser
    * hold `w` / `a` / `s` / `d` and scroll or move the mouse to drag the top /
      left / bottom / right edge of the grid. Hold two opposite ones (`a + d`,
      `w + s`) to slide the grid along, all four to move it
    * on a laptop touchpad, holding a letter key or `space` may switch the
      touchpad off (libinput's disable-while-typing). Press `ctrl` first, then
      the key: `ctrl + a + scroll` and `ctrl + space` work the same, and the
      touchpad stays on. This goes for `p` and `f` below too
    * hold `p` and scroll or move the mouse, or right-drag the canvas, to move
      the parameter `p`; `r` resets it to the example's value. Dragging it on
      its pad in the panel or with the right button, `shift` moves it 5×
      finer
    * blend from the identity to `f`, or through a stage (the homotopy), with
      `←` / `→`, `space + scroll`, or holding `f` and scrolling or moving the
      mouse
    * `space` (or `m`, or the Animate box) plays the blend back and forth, as
      it does when the visualizer opens or you pick an example, and pauses it;
      taking the homotopy in hand stops it too
    * **Copy link** copies a link to exactly this view. The page URL always
      shows it as well: the example, the formula, `p`, the grid, the coloring,
      the view, the stage and the homotopy, written as what differs from the
      example.
      Editing the `#…` part of the URL by hand works too
    * `e` steps to the next example
    * hold `x` or the "Hold to show source" button to peek at the source grid
    * `v` or the "Split view" box splits the window: the source grid on the
      left, its image on the right, each with its own view to pan and zoom. A
      window taller than wide, like a phone held upright, stacks them instead,
      source on top. Move or resize the source grid and watch its image
      follow. Pointing at a source point marks where it lands; pointing at the
      image marks every source point that lands there. `h` frames the source
      grid again
    * the control window has sliders for everything, with these shortcuts
      written underneath

## What I would love to explore next

**More homotopies, and better ones.** For now a homotopy is a weighted sum
of the stages, with weights that add up to 1: from g to f it is
(1 − t) g + t f. Every frame on the way is holomorphic, but nothing more is
asked of it. Its derivative (1 − t) g′ + t f′ can pass through 0, and there
the grid folds over for a moment, even when neither end folds.

I'd like to find homotopies between two functions that are special in a way
you can see, where the visual property is a mathematical one. For example:

* one that distorts the plane as little as possible on the way;
* one that keeps the change of scale as even as possible, so each point
  stretches at a steady rate from start to finish. Blending log f′ instead of
  f does exactly this: log |f′| then changes linearly in t at every point, and
  the map is the integral of the blended derivative. The derivative is then
  g′^(1 − t) f′^t, which is never 0 where g′ and f′ aren't, so the grid
  doesn't fold on the way either;
* one that stays in a family: from one Möbius map to another through Möbius
  maps only, so circles stay circles the whole way.

I'd also like more ways to look at a homotopy than playing it: drawing the
path each grid point takes, coloring the grid by how fast it moves, or
stacking the frames into a surface with t as height.

**The Riemann sphere.** Wrap the plane onto a sphere by stereographic
projection, so that infinity is a point like any other, and draw the maps
there. Many of them should look better on the sphere, and Möbius
transformations should look natural: each one is a motion of the sphere,
seen through the projection. z ↦ 1/z, for one, turns the sphere half a turn
about the real axis, swapping 0 and ∞. Arnold and Rogness show this in
[Möbius Transformations Revealed](https://www-users.cse.umn.edu/~arnold/moebius/),
and I'd like to be able to play with it: drag the sphere and watch the plane
follow. Poles would be points where the grid passes through ∞ rather than
running off the screen.

## Prior art

This builds on a long line of complex-function viewers:

* [David Bau's Conformal Map Viewer](http://davidbau.com/conformal/) (2013),
  the original interactive conformal map viewer
  ([source](https://github.com/davidbau/conformal),
  [blog post](https://davidbau.com/archives/2013/02/10/conformal_map_viewer.html)).
* [cplot](https://person594.github.io/cplot/) by person594, a WebGL take on
  Bau's viewer ([source](https://github.com/person594/cplot)).
* [SimplyComplex](https://wqferr.github.io/SimplyComplex/) by wqferr
  ([source](https://github.com/wqferr/SimplyComplex)).
* [Conformal-Maps](https://github.com/zolabar/Conformal-Maps) by zolabar,
  interactive conformal maps in Jupyter.
* [Terence Tao's complex function applet](https://www.math.ucla.edu/~tao/java/Complex.html)
  (UCLA), a guided tour of maps starting from the identity.
* [complex fun](https://faculty.fiu.edu/~theobald/complex_fun/) by Theobald (FIU).
* [Domain coloring](https://en.wikipedia.org/wiki/Domain_coloring), and Ricky
  Reusser's notebook on
  [adaptive contouring in fragment shaders](https://rreusser.github.io/notebooks/adaptive-contouring-in-fragment-shaders).

## License

Licensed under either of

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <https://www.apache.org/licenses/LICENSE-2.0>)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option. The bundled KaTeX fonts in `assets/fonts` keep their own
license (SIL Open Font License 1.1), and the vendored copy of nannou in
`vendor/nannou` keeps its own MIT license.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
