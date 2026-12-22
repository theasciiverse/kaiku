# xmrsplayer 0.15.0, as Kaiku carries it

The crate as published (MIT, https://codeberg.org/sbechet/xmrsplayer), with
one change for Kaiku, meant to go upstream:

- `XmrsPlayer::set_tempo_scale(scale)`: plays faster (> 1.0) or slower
  (< 1.0) than the module is written, without changing pitch. It scales the
  tick length in `Sequencer::samples_per_tick_q16`, the one place the tick
  length is worked out, so the module's own speed and BPM commands keep
  working on top of it. Kaiku slows its music as the journey darkens.

Kaiku's Cargo.toml points `xmrsplayer` here with `[patch.crates-io]`.
