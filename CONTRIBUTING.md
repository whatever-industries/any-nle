# Contributing to Any NLE

Use the [roadmap](docs/ROADMAP.md#where-work-is-tracked) to find the current
scope, pending checks, and held work. Use the [release notes](RELEASE_NOTES.md)
to see what is in the download.

Record open converter work in its owning roadmap section. Link to the
feature guide or test evidence there. When a plan is finished or superseded,
update the roadmap and retain the plan as history.

## Build and test from a public clone

Use the Rust release pinned in [rust-toolchain.toml](rust-toolchain.toml)
and Python 3.11 or later. Check `rustc --version` and `cargo --version` in the shell
that will run the build. Advance the pin when a newer stable release passes
qualification. The release workflow lists the [Linux build dependencies](.github/workflows/release.yml).

If Homebrew and Rustup are both installed, put the Rustup shims first on
PATH so the acceptance runner and its subprocesses use the repository pin.
With a standard Rustup installation on macOS, set it for the current shell
from the repository root.

```sh
export PATH="$HOME/.cargo/bin:$PATH"
rustc --version
cargo --version
```

Run these commands from the repository root. The public test profile uses
fixtures included in the clone and requires no editor installation.

```sh
cargo build --locked --release --manifest-path crates/Cargo.toml --bin any-nle --bin any-nle-gui
python3 scripts/public_acceptance.py --output crates/target/public-checks
python3 -m unittest discover -s scripts/release -p test_release.py -v
```

Use `public_acceptance.py` for the test profile supported by a public clone.
The full Premiere writer test suite uses local fixtures and helpers from the
private corpus. The public profile includes standalone Premiere preparation,
graph output, media links, bin layout, and headless wizard report checks.

Cargo places the executables in `crates/target/release/` by default. For
development, commands such as `any-nle --help` and `any-nle-gui --version`
work without the media backend. Source builds use external `ffmpeg` and
`ffprobe` for media preparation. OP1a rewrap requires version 8.1 of both
tools. Released packages bundle the pinned backend. See the
[release guide](docs/RELEASE.md) for backend setup.

### Linked-media fixture for a new adapter

Generate the PCM16 and PCM24 controls in a fresh scratch directory with
`python3 tests/linked_media_fixture.py generate DIRECTORY`. The generator
uses FFmpeg and writes the expected edits to `expected.json`. The control
uses two same-named pictures, a nonzero sequence start, and independent
audio trims on the two channels of a stereo WAV.

Author a timeline from those expectations in the editor under test. Save
and reopen it, capture graph/2, then run
`python3 tests/linked_media_fixture.py check-graph DIRECTORY GRAPH SEQUENCE_ID BITS`.
Use `--resolve-cache` to assert unknown WAV availability on Resolve source
captures. For a destination adapter, start from the saved graph and
check the written project's links, clocks, trims, and channel assignments
after reopen. Use `check-picture RENDER` to verify every counter frame.
Compare isolated PCM lanes against the destination editor's own control
with the same mix and export settings. The public suite exercises the
saved WAV cache and graph reload without an editor.

### AI-generated PNG fixtures

Give every new AI-generated test PNG a stable filename and a replay recipe.
Record the exact prompt, the visual features the test needs, the generator and
model version, the settings it exposes (including the seed when available),
and any reference images and post-processing steps. Specify the final raster,
color space and alpha requirements when they matter. Use shareable descriptions
and references for public fixtures.

Save test results as JSON alongside the recipe. Record the fixture name, the
checks run, expected and observed values, and units or tolerances where
applicable. Identify the editor and build for native checks. For example:

```json
{
  "fixture": "still-hold.png",
  "verification": "editor_reopen",
  "editor": { "name": "Premiere Pro", "version": "27.0.0", "build": 88 },
  "checks": {
    "duration_frames": { "expected": 48, "observed": 48 },
    "media_online": { "expected": true, "observed": true }
  }
}
```

A prompt and seed can recreate a suitable test image, but model output can
vary between runs or versions. For checks that depend on exact pixels,
generate the PNG with a deterministic script and verify its checksum, or
keep the smallest pinned PNG needed for the test. Keep automated acceptance
runnable from a checkout without a live image-generation service. Generated
copies can be cleared once the recipe has been replayed and the JSON results
and any required references are retained.

## Find the code

| Concern | Entry point |
| --- | --- |
| Wizard and shared job workflow | [crates/gui](crates/gui) and [crates/app](crates/app) |
| Avid decoding and source interpretation | [avid-reader](avid-reader) and [Avid adapter](crates/avid-adapter) |
| Portable edit facts and their validation | [graph/2](crates/graph) and [source graph guide](docs/SOURCE-GRAPH-MIGRATION.md) |
| Premiere preparation and native writing | [Premiere adapter](crates/premiere-adapter) and [prproj](prproj) |
| Internal Premiere and Resolve source reading, and Resolve writing | [Resolve adapter](crates/resolve-adapter) and [probe guide](docs/RESOLVE-SOURCE-READER.md) |
| Compatibility and differential references | [graph contracts](docs/GRAPH-MODEL.md) and [Python reference writer](src/avid2prproj) |

Keep portable edit facts in graph/2 and preserve editor-specific controls on
their source owner. Put destination defaults and approximations in
destination preparation. The [architecture decisions](docs/ARCHITECTURE.md)
record why these boundaries exist.

## Submit a change

1. **Use clean-room evidence.** Base format changes on public documentation
   or reproducible observations you make with files and tools you are
   authorized to use. Cite revision-pinned references when available. Keep
   third-party code provenance and license notices with any permitted reuse.
2. **Use shareable fixtures.** Prefer a small synthetic project and
   generated media with generic names. Keep private projects, footage,
   native returns, local paths, and credentials out of the PR and its history.
   Include a recipe when someone needs to reproduce an editor observation.
3. **State the scope.** Name the source and destination, editor builds,
   media profile, and affected control or edit. Describe what is preserved,
   any reported losses, and any input that must be refused.
4. **Report what was checked.** Run the relevant public tests. For changes
   to conversion semantics, exercise a success and a malformed or
   unsupported case. Distinguish structural read-back, editor reopen,
   rendered output, and checks still pending. The private corpus and
   release gates run separately.

Target current editor versions under the
[compatibility policy](docs/ROADMAP.md#editor-version-compatibility). Use the
[roadmap](docs/ROADMAP.md#where-work-is-tracked) for current status and keep
dated evidence with the feature it qualifies.
