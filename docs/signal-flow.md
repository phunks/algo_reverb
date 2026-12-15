# Algo Reverb signal flow

[Documentation index](README.md) · [Plugin guide](plugins.md)

These diagrams describe the current **Algo Reverb DiffFDN plugin**, not the
Classic library / CLI engine or Algo VN. View this page in a Markdown viewer
with Mermaid support to render the diagrams.

## Overall routing

Solid arrows carry audio. Dotted arrows carry detector signals or gain control.
Optional repeat stages pass audio through when inactive; Input Repeat and Space
Repeat are alternative placements of the same Slice Repeat effect, not two
simultaneously active effects.

```mermaid
flowchart TB
    IN["Main In<br/>Stereo L / R"]
    SC["Ducking In: Sidechain<br/>External stereo input"]

    IN --> DRY["Dry path<br/>Original stereo signal"]
    IN --> MONO["Wet input<br/>Mono = (L + R) / 2"]

    subgraph ENGINE["Reverb generation and wet effects"]
        MONO --> IRPT["Input Repeat<br/>Input mode only"]
        IRPT --> REV["DiffFDN Reverb / Peak Space<br/>Bundled room or imported IR seed<br/>Peak Space: two voices with output envelopes"]
        REV --> SRPT["Space Repeat<br/>Space mode only"]
    end

    subgraph DETECTOR["Ducking detection and control"]
        SELECT["Source selection<br/>Internal / External"]
        PEAK["Stereo peak<br/>max(abs(L), abs(R))"]
        ENV["Level / Transient detection<br/>Threshold and Amount<br/>Attack and Release"]
        SELECT -.-> PEAK
        PEAK -.-> ENV
    end

    IN -.->|Internal: unprocessed input| SELECT
    SC -.->|External| SELECT
    SRPT --> DUCK["Wet-only ducking gain"]
    ENV -.->|Gain reduction| DUCK

    DRY --> MIX["Equal-power Dry / Wet mix"]
    DUCK --> MIX
    MIX --> MGAIN["Output gain"]
    MGAIN --> MLIMIT["Main safety limiter<br/>Stereo-linked / -1 dBFS"]
    MLIMIT --> BYPASS["Bypass crossfade"]
    IN -->|Unity dry on Bypass| BYPASS
    BYPASS --> MAIN["Main Out<br/>Stereo"]

    DUCK --> WGAIN["Output gain<br/>Same knob as Main"]
    WGAIN --> WLIMIT["Independent Wet Out safety limiter<br/>Stereo-linked / -1 dBFS"]
    WLIMIT --> MUTE["Fade to silence on Bypass"]
    MUTE --> WET["Wet Out<br/>Stereo bus / no dry signal"]
```

The reverb-generation block includes the bundled room's fixed wet reference
trim (**-25.4 dB for Salon / -21.5 dB for Damped**) or the imported seed's output
calibration. These precede Space Repeat and ducking; they are not automatic
level control.

## Inside one DiffFDN voice

This simplified diagram shows the shared eight-line feedback network. Blocks
represent parallel line processing where applicable, rather than eight separate
reverbs. Peak Space envelopes and ducking are outside this feedback loop.

```mermaid
flowchart TB
    INPUT["Mono wet input"] --> DIFF["Input diffusion"]
    DIFF --> SUM["Distribute input to 8 lines<br/>Add returning feedback"]
    SUM --> RIGHT["Per-line right delays"]
    RIGHT --> SCAT["Scattering stages<br/>Matrix transforms and delays"]
    SCAT --> MATRIX["Live matrix control"]
    MATRIX --> LEFT["Per-line left delays"]
    LEFT --> ABS["Per-line absorption IIRs<br/>Additional Damping control"]
    ABS --> LOSS["Live loop controls<br/>High / Low / Mid damping<br/>T60 loss and Loop Diffusion"]
    LOSS --> DELAY["8 main feedback delays<br/>Optional delay modulation"]
    DELAY --> SUM

    LOSS --> WEIGHTS["Output-weighted sums"]
    WEIGHTS --> EQ["Output EQ"]
    EQ --> OUT["Voice wet output<br/>Then Peak Space envelopes, if enabled"]
```

- This is an **algorithmic reverb, not convolution**. Import IR seed estimates a
  delay/scattering network, absorption and output characteristics from a WAV IR;
  it does not replay that IR waveform.
- Wet excitation is always mono. Bundled rooms produce identical left/right wet
  samples. Stereo seeds can use different output weights and EQ for the two
  channels of one shared feedback network.
- With Peak Space enabled, two prebuilt copies alternate: the incoming voice
  receives excitation while the outgoing voice releases its existing tail.
  Decay / Swell / Swell Steps shape the audible output, not feedback gain.
  Peak Space adds a 5 ms wet-input predelay; Dry is not delayed.
- Peak Space detects onsets from its mono input, after Input Repeat when that
  mode is active. It does **not** use the ducking Sidechain input.
- Slice Repeat requires both Peak Space and Slice Repeat to be enabled. Its
  feedback, High Cut, High Pass, Groove Offset and Repeat Mix belong to the repeat
  stage, not the DiffFDN feedback loop or the plugin's Dry/Wet mix.

## Ducking and output behavior

| Item | Behavior |
| --- | --- |
| Ducking input bus | The host-visible name is **Sidechain**. External source uses this stereo bus; a disconnected bus is treated as silence. It is a detector input, not an audible feed into the reverb. |
| Internal detector | Uses the original Main In before mono summing, Input Repeat and reverb processing. |
| Level / Transient | Level follows sustained signal level; Transient responds to rises above a slower envelope. Threshold sets sensitivity, Amount caps reduction, and Attack / Release smooth it. There is no lookahead. |
| Ducking gain | Attenuates only the wet output. It does not directly attenuate Dry or the reverb's internal tail state. |
| Wet Out tap | After Peak Space, Slice Repeat and ducking, but before the Main Dry/Wet mix. Available with bundled rooms and imported seeds, even when Peak Space is off. |
| Dry/Wet knob | Affects Main only. Wet Out always contains wet-only audio, even at 0% Dry/Wet. |
| Output knob | Affects both Main and Wet Out, before their respective limiters. |
| Safety limiters | Independent stereo-linked, -1 dBFS sample-peak limiters for Main and Wet Out. They are not true-peak protection or loudness matching. |
| Bypass | Main crossfades to unity Dry, bypassing Output gain and limiting. Wet Out fades to silence. |

## Using separate Dry and Wet tracks

Enable the additional **Wet Out** stereo bus in a multi-output-capable VST3/CLAP
host and route it to another track. Set **Dry/Wet to 0%** to keep reverb out of
Main while receiving the wet signal on Wet Out.

Main's Dry signal still passes through Output gain and the Main limiter unless
Bypass is enabled. Do not enable Bypass to obtain separate Dry and Wet: it also
mutes Wet Out. Monitoring Main with a nonzero Dry/Wet setting alongside Wet Out
adds wet audio twice.