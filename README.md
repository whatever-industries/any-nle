# Any NLE

Any NLE is an alpha-stage converter for native video-editing projects. Source
readers capture edits and media relationships in a shared graph (graph/2).
Editor-specific writers use those facts to rebuild editable controls where
verified and report changes or omissions in Review.

| Route | Status |
| --- | --- |
| **Avid → Premiere 27** | Available in the published wizard and CLI. Convert selected Media Composer bins (`.avb`) to an editable Premiere project (`.prproj`). [Workflow and coverage](#convert-an-avid-project) |
| **Avid → Resolve** | macOS preview for qualified 1080p23.976 projects. Link supported managed and original media, or rewrap managed media to OP1a. [Avid → Resolve qualification](docs/ROADMAP.md#avid--resolve) |
| **Premiere ↔ Resolve** | Internal previews in both directions. Verified cases include editable multicam, mixed-rate timing, and independent audio trims. [Coverage by direction](docs/ROADMAP.md#premiere--resolve-conversion) |
| **Premiere → Avid** | Internal macOS prototype. Writes qualified cuts and transitions to a native Avid bin, including a mix of linked MP4 and managed DNxHD with independent mono lanes. Mixed-source verification covers saved output. [Tested profiles](docs/AVID-MANAGED-MEDIA-STAGING.md#mixed-managed-and-ume-edits) |
| **Resolve → Avid** | Planned product route with an early native output prototype. [Route roadmap](docs/ROADMAP.md#linked-media-conversion-readiness) |

The roadmap also tracks the [experimental FCPXML export](docs/ROADMAP.md#further-fcpxml-work).

## Download

[Download Any NLE](https://github.com/whatever-industries/any-nle/releases)
for macOS, Windows, or Linux. Packages include the wizard, CLI, and media tools.
See the [release notes](RELEASE_NOTES.md) for installation and checksums.

## Convert an Avid project

1. Open the wizard and select a project folder or individual Avid bins.
2. Select the bins to convert and point Any NLE to the source media.
3. Choose a clip mode. **Rewrap to native clips** is the wizard default
   and shows **Creates new media.** **Separate files**, **Grouped**, and
   **Merged** can link qualified media in place.
4. In Review, run preflight and check the media paths, blockers, and reported
   losses. Convert, then open the new project in Premiere.

In current source builds, linked modes also let you prefer verified camera
originals for picture and attach matching Avid media as proxies. Check the
[wizard guide](docs/GUI-WIZARD.md) and release notes for
the supported options in your build.

Standalone conversion works without Premiere installed for supported media.
On macOS, verified originals that need a Premiere media record can use an
optional installed helper with Premiere 27 running at Home.
[Premiere-assisted linking](tools/premiere-import-uxp/README.md#avid-to-premiere-wizard)

Supported transfers include bin organization and logging metadata, trims and
sequence timecode, markers and clip colors, and selected editable picture,
audio, and text controls. Qualified cases include reusable A/V subclips and
AutoSync items, editable JPEG and PNG matte masks, and Rec.709 source
interpretation for some linked originals. Support depends on the saved controls, media
profile, and clip mode. See the [linked AAF comparisons](docs/ROADMAP.md#avid--premiere)
for what Any NLE preserves and where equivalent transfer still needs work.

| To find | Read |
| --- | --- |
| Wizard setup, saved jobs, and Review | [Wizard guide](docs/GUI-WIZARD.md) |
| Direct links and rewrap profiles | [Direct linking](docs/SPLIT-EDIT-AUDIO-2026-11-06.md#premiere-27-direct-linking) and [media rewrap](docs/MEDIA-REWRAP.md) |
| Editable groups and text | [Avid Groups](docs/EDITABLE-GROUPS-2026-11-08.md) and [caption and text translation](docs/CAPTION-TEXT-TRANSLATION-2026-11-08.md) |
| Reusable AutoSync, track names, and disabled edits | [AutoSync source sequences](docs/SPLIT-EDIT-AUDIO-2026-11-06.md#reusable-autosync-source-sequences), [timeline track names](docs/SPLIT-EDIT-AUDIO-2026-11-06.md#timeline-track-names), and [disabled edits](docs/SPLIT-EDIT-AUDIO-2026-11-06.md#disabled-clip-occurrences) |
| Share a redacted report or use a local MCP client | [Share diagnostics](docs/GUI-WIZARD.md#share-diagnostics) |
| Moved files and relinking | [Verified relink](docs/VERIFIED-RELINK.md) |
| Conversion behavior and coverage by direction | [Decisions explained](docs/DECISIONS-EXPLAINED.md) and [roadmap](docs/ROADMAP.md#linked-media-conversion-readiness) |
| Current implementation and qualification priorities | [Next work](docs/ROADMAP.md#next-work) |

## Media coverage

These are representative tested profiles. Linking depends on the container,
codec variant, raster, exact frame rate, source clock, and physical audio layout.
Use **Review** in the wizard to check the media in your project.

| Route | Representative media |
| --- | --- |
| **Avid → Premiere 27** | Direct links for qualified managed DNxHD and DNxHR OP-Atom, AVC MOV and MP4, WAV, MP3, and stills. Rewrap covers additional managed DNx and ProRes variants. The macOS helper can import eligible originals when a Premiere media record is needed. [Direct links](docs/SPLIT-EDIT-AUDIO-2026-11-06.md#premiere-27-direct-linking) · [Rewrap](docs/MEDIA-REWRAP.md#managed-picture-and-mono-streams) |
| **Avid → Resolve** | The macOS preview covers 1080p23.976 with qualified managed DNxHR picture and mono siblings or linked AVC/AAC originals. Managed media can link in place or rewrap to OP1a. [Tested profiles](docs/ROADMAP.md#avid--resolve) |
| **Premiere → Resolve** | Internal writer with qualified ProRes, AVC, and selected HEVC picture, separate WAV, and selected embedded PCM or AAC layouts. Resolve Studio can supply Media Pool records for eligible originals. [Standalone and assisted linking](docs/RESOLVE-TURNOVER-IMPLEMENTATION.md#automatic-native-media-import-fallback) |
| **Resolve → Premiere** | Internal writer with qualified ProRes, selected RED R3D, stills, separate WAV, and scoped mono MP3. [Tested profiles](docs/RESOLVE-SOURCE-READER.md#editable-conversion-profiles) |
| **Premiere → Avid** | Internal writer with linked ProRes/WAV and AVC/AAC MP4, and reuse of qualified managed DNxHD OP-Atom with mono PCM24 siblings. [Tested profiles](docs/AVID-MANAGED-MEDIA-STAGING.md#replay-saved-premiere-and-resolve-projects) |
| **Resolve → Avid** | Early internal writer with linked ProRes MOV and PCM WAV. [Tested profile](docs/ROADMAP.md#resolve--avid) |

## Command line

Save settings from Review and replay them with the same job engine as the
wizard.

```sh
any-nle review --job SETTINGS.json
any-nle run --job SETTINGS.json
```

Review prints a machine-readable preflight report without creating the project
or media. See the [report and exit codes](docs/GUI-WIZARD.md#automation).

Or convert directly. Replace the example paths with your bin, media folder,
and a new project filename.

```sh
any-nle convert --from avid "Selected bin.avb" --media "Avid MediaFiles" \
  --to premiere "Converted.prproj" --bin-mode separate
```

Run `any-nle --help` for graph export and
[media preparation options](docs/MEDIA-REWRAP.md#current-cli). Existing
outputs are protected from replacement during conversion.

## Contributing

Start with [CONTRIBUTING.md](CONTRIBUTING.md) for the build, public test suite,
and clean-room evidence requirements. AI coding agents should also read
[AGENTS.md](AGENTS.md). The
[current architecture](docs/SOURCE-GRAPH-MIGRATION.md#boundaries) explains
how source adapters, the shared graph, and destination writers fit together.

## Thanks

Any NLE stands on the work of others:

- **[py-premiere](https://github.com/Pouf/py-premiere)** by Aurore Delaunay (MIT). Its
  reverse-engineered Premiere project model, verified against Premiere itself, is what lets
  Any NLE write native `.prproj` files without Premiere. A pinned fork is vendored in
  [`vendor/`](vendor/FORK.md) with its license.
- **[pyavb](https://github.com/markreidvfx/pyavb)** by Mark Reid (MIT). `avid-reader`'s bin
  decoding is a partial Rust port of it; see [`avid-reader/NOTICE`](avid-reader/NOTICE) and
  [`avid-reader/LICENSE-pyavb`](avid-reader/LICENSE-pyavb).
- **pr2resolve** by Ersiter. Its native format notes helped identify Resolve's
  speed maps, timeline In/Out marks, and linked audio fields. Any NLE checked
  those fields against native Resolve saves. [Repository](https://github.com/Ersiter/pr2resolve) · [Pinned format notes](https://github.com/Ersiter/pr2resolve/blob/61c8c9ec2a76496721718130f250c5b64fccd789/NATIVE_FORMAT.md)

Original bootstrap contributions: @whatever-industries.

## License

First-party Any NLE code is [MIT licensed](LICENSE). Third-party code keeps its own licenses; see [Third-party notices](THIRD_PARTY_NOTICES.md). The packaged FFmpeg tools use a pinned LGPL-only build with source and license materials included.
