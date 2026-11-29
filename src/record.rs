//! Recording: the visualizer renders a timeline of scenes to images without a
//! display, for clips, GIFs and stills made from the command line.
//!
//! ```text
//! conformal-visualizer --record OUT [--size WxH] [--fps N] [--duration S] [--ui] KEYFRAME...
//! ```
//!
//! A keyframe is a link (or its `#…` part) to show at a time in seconds,
//! written `SECONDS:LINK`, as in `4:#ex=escher&t=1`. A lone keyframe may leave
//! out its time. Between keyframes the zoom changes by the same factor each
//! second and the other numbers (parameter, grid, position, resolution,
//! homotopy, and in a split view the left side's view) change at a constant
//! rate. The rest (formula, coloring, stages, split) keeps the earlier
//! keyframe's until the next one. A keyframe without `t=`
//! plays the bend from the source grid to its image, as the app does when it
//! opens, until the next keyframe.
//!
//! `OUT` picks the output by its extension: `.mp4`, `.webm` or `.gif` for a
//! clip (made with ffmpeg), `.png` for a still of the last moment, and
//! anything else for a folder of numbered PNG frames.

use crate::scene::Scene;
use std::path::{Path, PathBuf};

/// The recording asked for on the command line.
#[derive(Clone, Debug, PartialEq)]
pub struct Recording {
    pub output: Output,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    /// Seconds from the first frame to the last.
    pub duration: f64,
    /// Whether the control window shows.
    pub ui: bool,
    /// In order of time.
    pub keyframes: Vec<Keyframe>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Keyframe {
    pub time: f64,
    pub scene: Scene,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Output {
    /// Numbered PNG frames in this folder.
    Frames(PathBuf),
    /// One PNG of the last moment.
    Still(PathBuf),
    /// A clip encoded by ffmpeg, of the kind its extension names.
    Clip(PathBuf),
}

/// Where along the homotopy a frame is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Homotopy {
    At(f64),
    /// The bend animation, started at this time (see `crate::morph`).
    Playing { since: f64 },
}

pub const USAGE: &str = "\
usage: conformal-visualizer --record OUT [--size WxH] [--fps N] [--duration S] [--ui] KEYFRAME...

  OUT         clip.mp4, clip.webm or clip.gif (needs ffmpeg), still.png, or a
              folder for numbered PNG frames
  KEYFRAME    SECONDS:LINK, a link or its #… part to show at that time, as in
              4:#ex=escher&t=1. A lone keyframe may leave out its time.
  --size      in pixels (default 1920x1080)
  --fps       frames per second (default 60)
  --duration  seconds (default: the last keyframe's time)
  --ui        show the control window";

const DEFAULT_SIZE: (u32, u32) = (1920, 1080);
const DEFAULT_FPS: f64 = 60.0;

impl Recording {
    /// The recording `args` (the whole command line) ask for: `None` if they
    /// don't start with `--record`, an error with what is wrong otherwise.
    pub fn from_args(args: &[String]) -> Result<Option<Self>, String> {
        let mut args = args.iter().skip(1).map(String::as_str);
        if args.next() != Some("--record") {
            return Ok(None);
        }
        let output = args.next().ok_or("--record needs an output")?;
        let (mut size, mut fps, mut duration, mut ui) = (DEFAULT_SIZE, DEFAULT_FPS, None, false);
        let mut keyframes = Vec::new();
        while let Some(arg) = args.next() {
            let mut value = || args.next().ok_or(format!("{arg} needs a value"));
            match arg {
                "--size" => {
                    let value = value()?;
                    size = value
                        .split_once('x')
                        .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
                        .filter(|&(w, h): &(u32, u32)| w > 0 && h > 0)
                        .ok_or(format!("--size takes WIDTHxHEIGHT, not {value}"))?;
                }
                "--fps" => fps = positive(arg, value()?)?,
                "--duration" => duration = Some(non_negative(arg, value()?)?),
                "--ui" => ui = true,
                _ if arg.starts_with("--") => return Err(format!("unknown option {arg}")),
                _ => keyframes.push(keyframe(arg)?),
            }
        }
        Self::new(output, size, fps, duration, ui, keyframes).map(Some)
    }

    fn new(
        output: &str,
        (width, height): (u32, u32),
        fps: f64,
        duration: Option<f64>,
        ui: bool,
        keyframes: Vec<(Option<f64>, Scene)>,
    ) -> Result<Self, String> {
        let output = Output::from_path(output);
        let keyframes = match keyframes.as_slice() {
            [] => return Err("--record needs at least one keyframe".into()),
            [(time, scene)] => vec![Keyframe {
                time: time.unwrap_or(0.0),
                scene: scene.clone(),
            }],
            _ => {
                let mut timed = Vec::new();
                for (time, scene) in keyframes {
                    let time = time.ok_or("with more than one keyframe, each needs its time")?;
                    timed.push(Keyframe { time, scene });
                }
                timed.sort_by(|a, b| a.time.total_cmp(&b.time));
                timed
            }
        };
        let last = keyframes.last().map_or(0.0, |k| k.time);
        let duration = duration.unwrap_or(last);
        if matches!(output, Output::Clip(_) | Output::Frames(_)) && duration <= 0.0 {
            return Err("a clip needs --duration or a keyframe after 0 s".into());
        }
        Ok(Recording { output, width, height, fps, duration, ui, keyframes })
    }

    /// How many frames to render.
    pub fn frames(&self) -> usize {
        match self.output {
            Output::Still(_) => 1,
            _ => ((self.duration * self.fps).round() as usize).max(1),
        }
    }

    /// The time of `frame` in seconds.
    pub fn time_of(&self, frame: usize) -> f64 {
        match self.output {
            Output::Still(_) => self.duration,
            _ => frame as f64 / self.fps,
        }
    }

    /// What shows at `time`.
    pub fn scene_at(&self, time: f64) -> (Scene, Homotopy) {
        let keyframes = &self.keyframes;
        // The first keyframe after `time`.
        let next = keyframes.partition_point(|k| k.time <= time);
        let (scene, homotopy) = if next == 0 || next == keyframes.len() {
            // Before the first keyframe or from the last on: hold it.
            let k = &keyframes[next.min(keyframes.len() - 1)];
            (k.scene.clone(), homotopy_of(&k.scene, k.time))
        } else {
            let (a, b) = (&keyframes[next - 1], &keyframes[next]);
            between(a, b, (time - a.time) / (b.time - a.time))
        };
        // A still of a playing bend shows where it ends: the image of the grid.
        let homotopy = match (&self.output, homotopy) {
            (Output::Still(_), Homotopy::Playing { .. }) if self.keyframes.len() == 1 => {
                Homotopy::At(1.0)
            }
            (_, homotopy) => homotopy,
        };
        (scene, homotopy)
    }
}

impl Output {
    fn from_path(path: &str) -> Self {
        let path = PathBuf::from(path);
        let extension = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
        match extension.as_deref() {
            Some("mp4" | "webm" | "gif") => Output::Clip(path),
            Some("png") => Output::Still(path),
            _ => Output::Frames(path),
        }
    }

    pub fn path(&self) -> &Path {
        match self {
            Output::Frames(path) | Output::Still(path) | Output::Clip(path) => path,
        }
    }
}

impl Recording {
    /// Where the frames go: the output folder, or a scratch folder that
    /// [`Recording::finish`] turns into the still or clip and removes.
    pub fn frames_dir(&self) -> PathBuf {
        match &self.output {
            Output::Frames(dir) => dir.clone(),
            _ => std::env::temp_dir().join(format!("conformal-visualizer-{}", std::process::id())),
        }
    }

    /// Makes room for the frames.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn prepare(&self) -> Result<(), String> {
        let dir = self.frames_dir();
        std::fs::create_dir_all(&dir).map_err(|e| format!("can't create {}: {e}", dir.display()))
    }

    /// Turns the frames into the output asked for, once they are all saved.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn finish(&self) -> Result<(), String> {
        let dir = self.frames_dir();
        let first = dir.join(frame_name(0));
        match &self.output {
            Output::Frames(_) => return Ok(()),
            Output::Still(path) => {
                std::fs::rename(&first, path)
                    .or_else(|_| std::fs::copy(&first, path).map(|_| ()))
                    .map_err(|e| format!("can't write {}: {e}", path.display()))?;
            }
            Output::Clip(path) => self.encode(&dir, path)?,
        }
        std::fs::remove_dir_all(&dir).map_err(|e| format!("can't remove {}: {e}", dir.display()))
    }

    /// Encodes the frames in `dir` with ffmpeg, into the format `path`'s
    /// extension names.
    #[cfg(not(target_arch = "wasm32"))]
    fn encode(&self, dir: &Path, path: &Path) -> Result<(), String> {
        let extension = path.extension().and_then(|e| e.to_str()).unwrap_or_default();
        // yuv420p, which players expect, needs an even width and height.
        let even = "crop=trunc(iw/2)*2:trunc(ih/2)*2";
        let codec: &[&str] = match extension.to_ascii_lowercase().as_str() {
            "mp4" => &["-vf", even, "-c:v", "libx264", "-preset", "slow", "-crf", "16",
                "-pix_fmt", "yuv420p", "-movflags", "+faststart"],
            "webm" => &["-vf", even, "-c:v", "libvpx-vp9", "-crf", "24", "-b:v", "0",
                "-pix_fmt", "yuv420p"],
            // One palette of 64 colors for the whole clip, from the ones that
            // change, without dithering, and only what changed redrawn: thin
            // colored lines on black stay crisp, and the file stays small.
            _ => &["-vf", "split[a][b];[a]palettegen=max_colors=64:stats_mode=diff[p];\
                [b][p]paletteuse=dither=none:diff_mode=rectangle"],
        };
        let status = std::process::Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-framerate", &self.fps.to_string(), "-i"])
            .arg(dir.join("frame_%06d.png"))
            .args(codec)
            .arg(path)
            .status()
            .map_err(|e| format!("can't run ffmpeg, which makes the clip: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("ffmpeg failed ({status}); the frames are in {}", dir.display()))
        }
    }
}

/// The name of frame `index` in a folder of frames, for ffmpeg's `%06d`.
pub fn frame_name(index: usize) -> String {
    format!("frame_{index:06}.png")
}

/// Reads `SECONDS:LINK`, or a bare link.
fn keyframe(arg: &str) -> Result<(Option<f64>, Scene), String> {
    let (time, link) = match arg.split_once(':') {
        Some((time, link)) if time.parse::<f64>().is_ok() => {
            (Some(non_negative("a keyframe's time", time)?), link)
        }
        _ => (None, arg),
    };
    let fragment = link.split_once('#').map_or(link, |(_, fragment)| fragment);
    Ok((time, Scene::from_fragment(fragment)))
}

fn positive(what: &str, value: &str) -> Result<f64, String> {
    value
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v > 0.0)
        .ok_or(format!("{what} takes a positive number, not {value}"))
}

fn non_negative(what: &str, value: &str) -> Result<f64, String> {
    value
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
        .ok_or(format!("{what} takes a number of seconds, not {value}"))
}

fn homotopy_of(scene: &Scene, since: f64) -> Homotopy {
    match scene.homotopy {
        Some(t) => Homotopy::At(t),
        None => Homotopy::Playing { since },
    }
}

/// The scene a fraction `s` of the way from keyframe `a` to keyframe `b`.
fn between(a: &Keyframe, b: &Keyframe, s: f64) -> (Scene, Homotopy) {
    let (a_scene, b_scene) = (&a.scene, &b.scene);
    let lerp = |x: f64, y: f64| x + (y - x) * s;
    let mut scene = a_scene.clone();
    scene.parameter = a_scene.parameter + (b_scene.parameter - a_scene.parameter) * s;
    scene.grid = std::array::from_fn(|i| lerp(a_scene.grid[i], b_scene.grid[i]));
    scene.resolution = lerp(a_scene.resolution, b_scene.resolution);
    scene.position = std::array::from_fn(|i| lerp(a_scene.position[i], b_scene.position[i]));
    // The same factor each second, so a long zoom keeps its pace.
    let zoom = |a: f64, b: f64| lerp(a.ln(), b.ln()).exp();
    scene.pixels_per_unit = zoom(a_scene.pixels_per_unit, b_scene.pixels_per_unit);
    if let (Some((a_at, a_zoom)), Some((b_at, b_zoom))) = (a_scene.source_view, b_scene.source_view) {
        let at = std::array::from_fn(|i| lerp(a_at[i], b_at[i]));
        scene.source_view = Some((at, zoom(a_zoom, b_zoom)));
    }
    let homotopy = match (a_scene.homotopy, b_scene.homotopy) {
        (Some(x), Some(y)) => Homotopy::At(lerp(x, y)),
        _ => homotopy_of(a_scene, a.time),
    };
    (scene, homotopy)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &[&str]) -> Vec<String> {
        std::iter::once("conformal-visualizer")
            .chain(line.iter().copied())
            .map(String::from)
            .collect()
    }

    fn record(line: &[&str]) -> Recording {
        Recording::from_args(&args(line)).unwrap().unwrap()
    }

    #[test]
    fn only_with_record_first() {
        assert_eq!(Recording::from_args(&args(&["#ex=escher"])), Ok(None));
        assert_eq!(Recording::from_args(&args(&[])), Ok(None));
    }

    #[test]
    fn reads_options_and_keyframes() {
        let r = record(&[
            "--record", "clip.MP4", "--size", "640x360", "--fps", "30", "--ui",
            "4:#ex=escher&t=1", "0:https://example.com/#ex=escher&t=0",
        ]);
        assert_eq!(r.output, Output::Clip("clip.MP4".into()));
        assert_eq!((r.width, r.height, r.fps, r.ui), (640, 360, 30.0, true));
        // Sorted by time, and the duration runs to the last.
        assert_eq!(r.keyframes.iter().map(|k| k.time).collect::<Vec<_>>(), [0.0, 4.0]);
        assert_eq!(r.keyframes[0].scene.homotopy, Some(0.0));
        assert_eq!(r.duration, 4.0);
        assert_eq!(r.frames(), 120);
        assert_eq!(r.time_of(60), 2.0);
    }

    #[test]
    fn says_what_is_wrong() {
        let error = |line: &[&str]| Recording::from_args(&args(line)).unwrap_err();
        assert!(error(&["--record"]).contains("output"));
        assert!(error(&["--record", "a.mp4"]).contains("keyframe"));
        assert!(error(&["--record", "a.mp4", "#ex=escher"]).contains("--duration"));
        assert!(error(&["--record", "a.mp4", "#ex=escher", "1:#ex=sine"]).contains("time"));
        assert!(error(&["--record", "a.mp4", "--size", "big", "#"]).contains("--size"));
        assert!(error(&["--record", "a.mp4", "--fps", "0", "#"]).contains("--fps"));
        assert!(error(&["--record", "a.mp4", "--loud", "#"]).contains("--loud"));
    }

    #[test]
    fn zooms_by_the_same_factor_each_second() {
        let r = record(&["--record", "a.mp4", "0:#view=0,0,100&t=1", "2:#view=0,0,1e6&t=1"]);
        let zoom = |time| r.scene_at(time).0.pixels_per_unit;
        assert!((zoom(1.0) - 1e4).abs() < 1e-6);
        assert!((zoom(0.5) / zoom(0.0) - zoom(1.5) / zoom(1.0)).abs() < 1e-9);
    }

    #[test]
    fn moves_numbers_steadily_and_holds_the_rest() {
        let r = record(&[
            "--record", "a.mp4",
            "0:#f=z&p=0,0&t=0&color=white",
            "2:#f=z*z&p=2,4&t=1&color=stretch",
        ]);
        let (scene, homotopy) = r.scene_at(0.5);
        assert_eq!(scene.parameter, num::Complex::new(0.5, 1.0));
        assert_eq!(homotopy, Homotopy::At(0.25));
        assert_eq!(scene.formula, "z");
        assert_eq!(scene.coloring, crate::scene::Coloring::White);
        // From the last keyframe on, it shows that one.
        let (scene, homotopy) = r.scene_at(2.0);
        assert_eq!((scene.formula.as_str(), homotopy), ("z*z", Homotopy::At(1.0)));
        assert_eq!(r.scene_at(9.0).0.formula, "z*z");
    }

    #[test]
    fn the_split_view_moves_its_left_side_too() {
        let r = record(&["--record", "a.mp4", "0:#split=1&sview=0,0,100&t=1", "2:#split=1&sview=2,0,1e4&t=1"]);
        let (scene, _) = r.scene_at(1.0);
        assert!(scene.split);
        let ([x, _], zoom) = scene.source_view.unwrap();
        assert!((x - 1.0).abs() < 1e-9 && (zoom - 1e3).abs() < 1e-6);
    }

    #[test]
    fn a_keyframe_without_t_plays_the_bend() {
        let r = record(&["--record", "a.gif", "--duration", "6", "#ex=escher"]);
        assert_eq!(r.scene_at(3.0).1, Homotopy::Playing { since: 0.0 });
        let r = record(&["--record", "a.mp4", "0:#ex=escher&t=0", "2:#ex=escher", "5:#ex=sine&t=1"]);
        assert_eq!(r.scene_at(3.0).1, Homotopy::Playing { since: 2.0 });
    }

    #[test]
    fn a_still_shows_the_end() {
        let r = record(&["--record", "a.png", "#ex=escher"]);
        assert_eq!((r.frames(), r.time_of(0)), (1, 0.0));
        assert_eq!(r.scene_at(0.0).1, Homotopy::At(1.0));
        let r = record(&["--record", "a.png", "0:#t=0", "3:#t=0.5"]);
        assert_eq!(r.scene_at(r.time_of(0)).1, Homotopy::At(0.5));
    }
}
